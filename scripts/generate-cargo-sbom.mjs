#!/usr/bin/env node
/**
 * Generate a minimal CycloneDX 1.5 SBOM for the resolved Cargo workspace.
 *
 * The package graph is taken from `cargo metadata --locked`; this script
 * does not resolve or modify dependencies.
 */
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { randomUUID } from "node:crypto";
import { dirname, resolve } from "node:path";

const outputPath = resolve(process.argv[2] ?? "artifacts/onyx-slint-sbom.cdx.json");
const metadata = JSON.parse(
  execFileSync("cargo", ["metadata", "--locked", "--format-version", "1"], {
    encoding: "utf8",
    // Large workspace dependency graphs exceed Node\'s default 1 MiB buffer.
    maxBuffer: 64 * 1024 * 1024,
    stdio: ["ignore", "pipe", "inherit"],
  }),
);

const workspaceMembers = new Set(metadata.workspace_members);
const packages = metadata.packages;
const refs = new Map(
  packages.map((pkg) => [
    pkg.id,
    `urn:onyx:cargo:${encodeURIComponent(pkg.id)}`,
  ]),
);

const components = packages.map((pkg) => {
  const component = {
    type: ["desktop-slint", "admin-slint"].includes(pkg.name) ? "application" : "library",
    "bom-ref": refs.get(pkg.id),
    name: pkg.name,
    version: pkg.version,
    properties: [
      { name: "onyx:cargo:package-id", value: pkg.id },
      { name: "onyx:cargo:workspace-member", value: String(workspaceMembers.has(pkg.id)) },
    ],
  };
  if (pkg.source) {
    component.properties.push({ name: "onyx:cargo:source", value: pkg.source });
  }
  if (pkg.license) {
    component.licenses = [{ expression: pkg.license }];
  }
  if (pkg.description) {
    component.description = pkg.description;
  }
  return component;
});

const dependencies = (metadata.resolve?.nodes ?? []).map((node) => ({
  ref: refs.get(node.id),
  dependsOn: [...new Set(
    node.deps.map((dependency) => refs.get(dependency.pkg)).filter(Boolean),
  )].sort(),
}));

const bom = {
  bomFormat: "CycloneDX",
  specVersion: "1.5",
  serialNumber: `urn:uuid:${randomUUID()}`,
  version: 1,
  metadata: {
    timestamp: new Date().toISOString(),
    component: {
      type: "application",
      "bom-ref": "urn:onyx:slint-preview",
      name: "ONYX Slint Desktop and Admin Preview",
      version: process.env.GITHUB_REF_NAME ?? "unreleased",
      properties: [
        { name: "onyx:source:commit", value: process.env.GITHUB_SHA ?? "unknown" },
        { name: "onyx:build:target", value: process.env.CARGO_BUILD_TARGET ?? "runner-default" },
        { name: "onyx:api-origin", value: process.env.ONYX_API_ORIGIN ?? "not-set" },
      ],
    },
  },
  components,
  dependencies,
};

mkdirSync(dirname(outputPath), { recursive: true });
writeFileSync(outputPath, `${JSON.stringify(bom, null, 2)}\n`);
JSON.parse(readFileSync(outputPath, "utf8"));
process.stdout.write(`Wrote ${components.length} components to ${outputPath}\n`);
