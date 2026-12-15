#!/usr/bin/env node
// Validates C-09 API fixtures against shared/fixtures/api-fixture.schema.json.
// Uses only Node built-ins so CI does not need an extra JSON Schema dependency.
// Supports the JSON Schema 2020-12 subset used by the ONYX API fixture schema.

import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const schemaPath = join(root, "shared/fixtures/api-fixture.schema.json");
const validDir = join(root, "shared/fixtures/valid");
const invalidDir = join(root, "shared/fixtures/invalid");

function typeMatches(value, type) {
  if (Array.isArray(type)) return type.some((candidate) => typeMatches(value, candidate));
  switch (type) {
    case "object":
      return value !== null && typeof value === "object" && !Array.isArray(value);
    case "array":
      return Array.isArray(value);
    case "string":
      return typeof value === "string";
    case "integer":
      return typeof value === "number" && Number.isInteger(value);
    case "number":
      return typeof value === "number" && Number.isFinite(value);
    case "boolean":
      return typeof value === "boolean";
    case "null":
      return value === null;
    default:
      throw new Error(`unsupported schema type: ${String(type)}`);
  }
}

function equalJson(left, right) {
  return JSON.stringify(left) === JSON.stringify(right);
}

function validate(schema, value, path = "$") {
  const errors = [];
  if (schema === true || schema === undefined) return errors;
  if (schema === false) return [`${path}: schema rejects all values`];

  if (schema.type !== undefined && !typeMatches(value, schema.type)) {
    return [`${path}: expected type ${JSON.stringify(schema.type)}`];
  }
  if (schema.const !== undefined && !equalJson(value, schema.const)) {
    errors.push(`${path}: expected const ${JSON.stringify(schema.const)}`);
  }
  if (schema.enum !== undefined && !schema.enum.some((candidate) => equalJson(value, candidate))) {
    errors.push(`${path}: value is not in enum`);
  }
  if (typeof value === "string") {
    if (schema.minLength !== undefined && value.length < schema.minLength) {
      errors.push(`${path}: shorter than minLength ${schema.minLength}`);
    }
    if (schema.maxLength !== undefined && value.length > schema.maxLength) {
      errors.push(`${path}: longer than maxLength ${schema.maxLength}`);
    }
    if (schema.pattern !== undefined && !new RegExp(schema.pattern).test(value)) {
      errors.push(`${path}: does not match pattern ${schema.pattern}`);
    }
  }
  if (typeof value === "number") {
    if (schema.minimum !== undefined && value < schema.minimum) {
      errors.push(`${path}: below minimum ${schema.minimum}`);
    }
    if (schema.maximum !== undefined && value > schema.maximum) {
      errors.push(`${path}: above maximum ${schema.maximum}`);
    }
  }
  if (Array.isArray(value) && schema.items !== undefined) {
    value.forEach((item, index) => {
      errors.push(...validate(schema.items, item, `${path}[${index}]`));
    });
  }
  if (value !== null && typeof value === "object" && !Array.isArray(value)) {
    for (const key of schema.required ?? []) {
      if (!Object.prototype.hasOwnProperty.call(value, key)) {
        errors.push(`${path}: missing required property ${key}`);
      }
    }
    const properties = schema.properties ?? {};
    const additionalSchemas = schema.additionalProperties;
    for (const [key, entry] of Object.entries(value)) {
      if (Object.prototype.hasOwnProperty.call(properties, key)) {
        errors.push(...validate(properties[key], entry, `${path}.${key}`));
      } else if (additionalSchemas === false) {
        errors.push(`${path}: unexpected property ${key}`);
      } else if (additionalSchemas !== undefined && additionalSchemas !== true) {
        errors.push(...validate(additionalSchemas, entry, `${path}.${key}`));
      }
    }
  }
  if (Array.isArray(schema.allOf)) {
    schema.allOf.forEach((subschema, index) => {
      errors.push(...validate(subschema, value, `${path}<allOf ${index}>`));
    });
  }
  if (schema.if !== undefined) {
    const conditionPassed = validate(schema.if, value, path).length === 0;
    if (conditionPassed && schema.then !== undefined) {
      errors.push(...validate(schema.then, value, path));
    } else if (!conditionPassed && schema.else !== undefined) {
      errors.push(...validate(schema.else, value, path));
    }
  }
  if (Array.isArray(schema.anyOf)) {
    const branches = schema.anyOf.map((subschema) => validate(subschema, value, path));
    if (!branches.some((branch) => branch.length === 0)) {
      errors.push(`${path}: did not satisfy any anyOf branch`);
      for (const branch of branches) errors.push(...branch);
    }
  }
  return errors;
}

function loadJson(path) {
  return JSON.parse(readFileSync(path, "utf8"));
}

function loadFixtures(dir) {
  return readdirSync(dir)
    .filter((name) => name.endsWith(".json"))
    .sort()
    .map((name) => {
      const path = join(dir, name);
      return { name, path, fixture: loadJson(path) };
    });
}

const schema = loadJson(schemaPath);
const failures = [];

if (schema.$id !== "urn:onyx:api-fixture:1.0") {
  failures.push(`schema $id must be urn:onyx:api-fixture:1.0 (got ${String(schema.$id)})`);
}

const validFixtures = loadFixtures(validDir);
const invalidFixtures = loadFixtures(invalidDir);

if (validFixtures.length === 0) failures.push("no valid fixtures found");
if (invalidFixtures.length === 0) failures.push("no invalid fixtures found");

for (const { name, path, fixture } of validFixtures) {
  const errors = validate(schema, fixture);
  if (errors.length > 0) {
    failures.push(`valid fixture ${relative(root, path)} failed validation:\n  ${errors.join("\n  ")}`);
  } else if (fixture.fixture_id !== name.replace(/\.json$/, "")) {
    failures.push(`${relative(root, path)}: fixture_id must equal file stem ${name.replace(/\.json$/, "")}`);
  }
}

for (const { path, fixture } of invalidFixtures) {
  const errors = validate(schema, fixture);
  if (errors.length === 0) {
    failures.push(`invalid fixture ${relative(root, path)} unexpectedly validated; add a schema-breaking defect`);
  }
}

if (failures.length > 0) {
  console.error("API fixture validation failed:");
  for (const failure of failures) console.error(`- ${failure}`);
  process.exit(1);
}

console.log(
  `API fixture validation passed: schema ${schema.$id}, ${validFixtures.length} valid fixture(s), ` +
    `${invalidFixtures.length} invalid fixture(s).`,
);
