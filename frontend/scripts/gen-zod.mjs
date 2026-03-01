import fs from "fs/promises";
import path from "path";
import { jsonSchemaToZod } from "json-schema-to-zod";
import prettier from "prettier";

function convertToZodV4(code) {
  // Simple string format validators that became top-level
  const simpleFormats = ["uuid", "email", "url", "cuid", "cuid2", "ulid"];
  for (const format of simpleFormats) {
    // Match z.string().format() with possible whitespace
    const regex = new RegExp(`z\\.string\\(\\)\\.${format}\\(\\)`, "g");
    code = code.replace(regex, `z.${format}()`);
  }

  // ISO date/time formats moved to z.iso namespace
  const isoFormats = ["datetime", "date", "time", "duration"];
  for (const format of isoFormats) {
    const regex = new RegExp(`z\\.string\\(\\)\\.${format}\\(\\)`, "g");
    code = code.replace(regex, `z.iso.${format}()`);
  }

  // z.string().ip() → z.ipv4() (default, can also be ipv6)
  code = code.replace(/z\.string\(\)\.ip\(\)/g, "z.ipv4()");

  return code;
}

const schemaDir = "../schemas";
const outDir = "./src/generated";

// Clear and recreate output directory
await fs.rm(outDir, { recursive: true, force: true });
await fs.mkdir(outDir, { recursive: true });

for (const file of await fs.readdir(schemaDir)) {
  if (!file.endsWith(".json")) continue;

  const json = JSON.parse(
    await fs.readFile(path.join(schemaDir, file), "utf8"),
  );

  let zodSchema =
    'import { z } from "zod"\n\n' +
    json
      .map((typeJson) => {
        const typeName = typeJson.title || file.replace(".json", "");

        return jsonSchemaToZod(typeJson, {
          name: typeName + "Schema",
          module: "esm",
          type: typeName,
          noImport: true,
        });
      })
      .join("\n");

  // Convert v3 syntax to v4
  zodSchema = convertToZodV4(zodSchema);

  const formatted = await prettier.format(zodSchema, {
    parser: "typescript",
  });

  await fs.writeFile(
    path.join(outDir, file.replace(".json", ".ts")),
    formatted,
  );
}

console.log("✅ Zod types updated (v4 syntax)");
