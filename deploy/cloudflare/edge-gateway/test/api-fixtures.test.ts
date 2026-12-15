import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const root = fileURLToPath(new URL("../../../../", import.meta.url));

describe("C-09 API fixture schema", () => {
  it("uses the dedicated API fixture schema separately from diagnostics and SQL fixtures", () => {
    const schema = JSON.parse(readFileSync(
      root + "shared/fixtures/api-fixture.schema.json",
      "utf8",
    )) as { $id: string; properties: { schema_version: { const: string } } };
    expect(schema.$id).toBe("urn:onyx:api-fixture:1.0");
    expect(schema.properties.schema_version.const).toBe("1.0");

    const diagnostic = JSON.parse(readFileSync(
      root + "shared/diagnostics/diagnostic-event.schema.json",
      "utf8",
    )) as { $id: string };
    expect(diagnostic.$id).toBe("urn:onyx:diagnostic-event:1.0");
    expect(schema.$id).not.toBe(diagnostic.$id);
  });

  it("validates valid fixtures and rejects invalid fixtures with the committed validator", () => {
    const result = spawnSync(
      process.execPath,
      [root + "scripts/verify/validate-api-fixtures.mjs"],
      { encoding: "utf8" },
    );
    expect(result.status, result.stderr || result.stdout).toBe(0);
    expect(result.stdout).toContain("API fixture validation passed");
  });
});
