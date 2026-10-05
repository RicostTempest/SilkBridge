#!/usr/bin/env node
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const packageRoot = dirname(dirname(fileURLToPath(import.meta.url)));
const binaryName = process.platform === "win32" ? "swagger_local_workbench_mcp.exe" : "swagger_local_workbench_mcp";
const candidates = [
  process.env.SWAGGER_LOCAL_WORKBENCH_MCP_BIN,
  join(packageRoot, "bin", binaryName),
  join(packageRoot, "..", "..", "target", "release", binaryName),
  join(packageRoot, "..", "..", "target", "debug", binaryName)
].filter(Boolean);
const binary = candidates.find((candidate) => existsSync(candidate));
if (!binary) {
  console.error("SilkBridge MCP native binary was not found. Set SWAGGER_LOCAL_WORKBENCH_MCP_BIN or install a native package.");
  process.exit(1);
}

const child = spawn(binary, process.argv.slice(2), { stdio: "inherit", env: process.env });
child.on("error", (error) => { console.error(error.message); process.exit(1); });
child.on("exit", (code, signal) => { process.exit(code ?? (signal ? 1 : 0)); });
