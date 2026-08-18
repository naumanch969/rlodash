#!/usr/bin/env node
'use strict';
const path = require('path');
const { execSync } = require('child_process');
const _ = require('./index.js');

const projRoot = path.join(__dirname, '..');
const cmd = process.argv[2];

if (cmd === 'bench') {
  const output = execSync('cargo run --bin bench --release', { cwd: projRoot, encoding: 'utf8', timeout: 30000 });
  console.log(output);
} else if (cmd === 'test') {
  const output = execSync('cargo test -- --nocapture', { cwd: projRoot, encoding: 'utf8', timeout: 30000 });
  console.log(output);
} else {
  console.log('rlodash v4.18.1');
  console.log('Usage: rlodash <command>');
  console.log('Commands: bench, test');
}
