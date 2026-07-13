#!/usr/bin/env node
/**
 * Thin launcher for the Lingshu native binary.
 *
 * This script is the `bin` entry point for `lingshu-cli` on npm.
 * It resolves the platform-specific binary installed by `postinstall`,
 * then spawns it with all arguments forwarded.
 */

'use strict';

const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const { ensureInstalledBinary, readBinaryVersion } = require('../scripts/install');

const BINARY  = process.platform === 'win32' ? 'lingshu.exe' : 'lingshu';
const BIN_DIR = path.join(__dirname, BINARY);
const PACKAGE_VERSION = require('../package.json').version;

async function main() {
  const installedVersion = readBinaryVersion(BIN_DIR);
  if (!fs.existsSync(BIN_DIR) || installedVersion !== PACKAGE_VERSION) {
    await ensureInstalledBinary();
  }

  if (!fs.existsSync(BIN_DIR)) {
    console.error(
      `[lingshu-cli] Native binary not found at: ${BIN_DIR}\n` +
      `[lingshu-cli] Re-run: npm install lingshu-cli\n` +
      `[lingshu-cli] Or install from source: cargo install lingshu-cli`
    );
    process.exit(1);
  }

  const result = spawnSync(BIN_DIR, process.argv.slice(2), {
    stdio: 'inherit',
    env: {
      ...process.env,
      LINGSHU_INSTALL_METHOD: 'npm',
      LINGSHU_WRAPPER_VERSION: PACKAGE_VERSION,
      LINGSHU_BINARY_VERSION: PACKAGE_VERSION,
    },
  });

  process.exit(result.status ?? 1);
}

main().catch((error) => {
  console.error(`[lingshu-cli] ${error.message}`);
  process.exit(1);
});
