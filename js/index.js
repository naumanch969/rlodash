'use strict';

let native;
try {
  native = require('../target/release/liblodash_napi');
} catch (e) {
  try {
    native = require('../target/debug/liblodash_napi');
  } catch (e2) {
    try {
      native = require('lodash');
    } catch (e3) {
      throw new Error('rlodash: Could not load native module or JS lodash fallback');
    }
  }
}
module.exports = native;
