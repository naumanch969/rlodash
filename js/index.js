'use strict';

const path = require('path');
const fs = require('fs');

let native;
const candidates = [
  path.join(__dirname, 'rlodash.node'),
  path.join(__dirname, '..', 'target', 'release', 'rlodash.node'),
  path.join(__dirname, '..', 'target', 'release', 'librlopsdy.dylib'),
  path.join(__dirname, '..', 'target', 'release', 'libr_lodash.dylib'),
];
for (const p of candidates) {
  if (fs.existsSync(p)) {
    try { native = require(p); break; } catch (e) {}
  }
}
const _native = native;

function stringify(v) {
  if (v === undefined) return 'undefined';
  return JSON.stringify(v);
}

function parse(jsonStr) {
  if (typeof jsonStr !== 'string') return jsonStr;
  try { return JSON.parse(jsonStr); } catch { return jsonStr; }
}

const r = {};

// Array methods
r.uniq = (arr) => _native && _native.uniq ? parse(_native.uniq(stringify(arr))) : [...new Set(arr)];
r.chunk = (arr, size) => _native && _native.chunk ? parse(_native.chunk(stringify(arr), size)) : (() => { const res=[]; for(let i=0;i<arr.length;i+=size){res.push(arr.slice(i,i+size))} return res; })();
r.flatten = (arr) => _native && _native.flatten ? parse(_native.flatten(stringify(arr))) : arr.flat(1);
r.flattenDeep = (arr) => _native && _native.flattenDeep ? parse(_native.flattenDeep(stringify(arr))) : arr.flat(Infinity);
r.flattenDepth = (arr, depth) => _native && _native.flattenDepth ? parse(_native.flattenDepth(stringify(arr), depth)) : arr.flat(depth);
r.compact = (arr) => _native && _native.compact ? parse(_native.compact(stringify(arr))) : arr.filter(Boolean);
r.head = (arr) => _native && _native.head ? parse(_native.head(stringify(arr))) : arr[0];
r.last = (arr) => _native && _native.last ? parse(_native.last(stringify(arr))) : arr[arr.length-1];
r.tail = (arr) => _native && _native.tail ? parse(_native.tail(stringify(arr))) : arr.slice(1);
r.initial = (arr) => _native && _native.initial ? parse(_native.initial(stringify(arr))) : arr.slice(0,-1);
r.nth = (arr, n) => _native && _native.nth ? parse(_native.nth(stringify(arr), n)) : arr[n < 0 ? arr.length+n : n];
r.slice = (arr, start, end) => _native && _native.sliceFn ? parse(_native.sliceFn(stringify(arr), start, end)) : arr.slice(start, end);
r.take = (arr, n) => _native && _native.take ? parse(_native.take(stringify(arr), n)) : arr.slice(0, n);
r.takeRight = (arr, n) => _native && _native.takeRightFn ? parse(_native.takeRightFn(stringify(arr), n)) : arr.slice(-n);
r.drop = (arr, n) => _native && _native.dropFn ? parse(_native.dropFn(stringify(arr), n)) : arr.slice(n);
r.dropRight = (arr, n) => _native && _native.dropRightFn ? parse(_native.dropRightFn(stringify(arr), n)) : arr.slice(0, -n || arr.length);
r.reverse = (arr) => _native && _native.reverseFn ? parse(_native.reverseFn(stringify(arr))) : [...arr].reverse();
r.sortBy = (arr) => _native && _native.sortByFn ? parse(_native.sortByFn(stringify(arr))) : [...arr].sort();

// Multi-array operations
r.difference = (arr, vals) => _native && _native.differenceFn ? parse(_native.differenceFn(stringify(arr), stringify(vals))) : arr.filter(x => !vals.includes(x));
r.union = (arr, ...arrays) => _native && _native.unionFn ? parse(_native.unionFn(stringify(arr), stringify([arr, ...arrays]))) : [...new Set([arr, ...arrays].flat())];
r.without = (arr, ...values) => _native && _native.withoutFn ? parse(_native.withoutFn(stringify(arr), stringify(values))) : arr.filter(x => !values.includes(x));
r.intersection = (arr, ...arrays) => _native && _native.intersectionFn ? parse(_native.intersectionFn(stringify(arr), stringify([arr, ...arrays]))) : arr.filter(x => arrays.every(a => a.includes(x)));
r.xor = (arr, ...arrays) => _native && _native.xorFn ? parse(_native.xorFn(stringify(arr), stringify([arr, ...arrays]))) : [arr, ...arrays].flat().filter(x => { const c=[arr,...arrays].flat().filter(v=>v===x).length; return c===1; });

r.sortedIndex = (arr, val) => _native && _native.sortedIndexFn ? _native.sortedIndexFn(stringify(arr), stringify(val)) : (() => { const i = arr.findIndex(x => x >= val); return i === -1 ? arr.length : i; })();
r.sortedLastIndex = (arr, val) => _native && _native.sortedLastIndexFn ? _native.sortedLastIndexFn(stringify(arr), stringify(val)) : (() => { const i = arr.findLastIndex(x => x > val); return i === -1 ? arr.length : i; })();
r.sortedUniq = (arr) => _native && _native.sortedUniqFn ? parse(_native.sortedUniqFn(stringify(arr))) : [...new Set(arr)];
r.zipObject = (props, values) => _native && _native.zipObjectFn ? parse(_native.zipObjectFn(stringify(props), stringify(values))) : (() => { const o={}; props.forEach((k,i)=>{o[k]=values[i]}); return o; })();
r.fromPairs = (pairs) => _native && _native.fromPairsFn ? parse(_native.fromPairsFn(stringify(pairs))) : Object.fromEntries(pairs);

// Lang / type checking
const typeCheckFns = [
  { js: 'isArray', native: 'isArray', fallback: (v) => Array.isArray(v) },
  { js: 'isBoolean', native: 'isBoolean', fallback: (v) => typeof v === 'boolean' },
  { js: 'isDate', native: 'isDate', fallback: (v) => v instanceof Date },
  { js: 'isEmpty', native: 'isEmpty', fallback: (v) => Array.isArray(v) ? v.length === 0 : (v === null || v === undefined || v === '') },
  { js: 'isError', native: 'isError', fallback: (v) => v instanceof Error },
  { js: 'isFunction', native: 'isFunction', fallback: (v) => typeof v === 'function' },
  { js: 'isInteger', native: 'isInteger', fallback: (v) => Number.isInteger(v) },
  { js: 'isMap', native: 'isMap', fallback: (v) => v instanceof Map },
  { js: 'isNaN', native: 'isNan', fallback: (v) => Number.isNaN(v) },
  { js: 'isNull', native: 'isNull', fallback: (v) => v === null },
  { js: 'isNumber', native: 'isNumber', fallback: (v) => typeof v === 'number' },
  { js: 'isObject', native: 'isObject', fallback: (v) => typeof v === 'object' && v !== null },
  { js: 'isObjectLike', native: 'isObjectLike', fallback: (v) => typeof v === 'object' && v !== null && typeof v !== 'function' },
  { js: 'isPlainObject', native: 'isPlainObject', fallback: (v) => Object.getPrototypeOf(v) === Object.prototype },
  { js: 'isRegExp', native: 'isRegExp', fallback: (v) => v instanceof RegExp },
  { js: 'isSet', native: 'isSet', fallback: (v) => v instanceof Set },
  { js: 'isString', native: 'isString', fallback: (v) => typeof v === 'string' },
  { js: 'isSymbol', native: 'isSymbol', fallback: (v) => typeof v === 'symbol' },
  { js: 'isUndefined', native: 'isUndefined', fallback: (v) => v === undefined },
  { js: 'isWeakMap', native: 'isWeakMap', fallback: (v) => v instanceof WeakMap },
  { js: 'isWeakSet', native: 'isWeakSet', fallback: (v) => v instanceof WeakSet },
  { js: 'isSafeInteger', native: 'isSafeInteger', fallback: (v) => Number.isSafeInteger(v) },
  { js: 'isArguments', native: 'isArguments', fallback: (v) => !!v && typeof v === 'object' && Object.prototype.hasOwnProperty.call(v, 'callee') },
  { js: 'isArrayLike', native: 'isArrayLike', fallback: (v) => !!v && typeof v !== 'function' && 'length' in v },
  { js: 'isArrayLikeObject', native: 'isArrayLikeObject', fallback: (v) => Array.isArray(v) || (typeof v === 'object' && v !== null && 'length' in v) },
  { js: 'isNil', native: 'isNil', fallback: (v) => v == null },
  { js: 'isFinite', native: 'isFinite', fallback: (v) => typeof v === 'number' && Number.isFinite(v) },
];

typeCheckFns.forEach(({ js, native: n, fallback }) => {
  r[js] = (v) => {
    try {
      if (_native && _native[n]) return _native[n](JSON.stringify(v));
    } catch (e) {}
    return fallback(v);
  };
});

// Equality
r.isEqual = (a, b) => _native && _native.isEqual ? _native.isEqual(stringify(a), stringify(b)) : JSON.stringify(a) === JSON.stringify(b);
r.isMatch = (obj, src) => _native && _native.isMatch ? _native.isMatch(stringify(obj), stringify(src)) : Object.keys(src).every(k => obj[k] === src[k]);

// Object methods
r.keys = (obj) => _native && _native.keysFn ? parse(_native.keysFn(stringify(obj))) : Object.keys(obj);
r.values = (obj) => _native && _native.valuesFn ? parse(_native.valuesFn(stringify(obj))) : Object.values(obj);
r.get = (obj, p) => _native && _native.getFn ? parse(_native.getFn(stringify(obj), p)) : p.split('.').reduce((o, k) => o?.[k], obj);
r.set = (obj, p, val) => _native && _native.setFn ? parse(_native.setFn(stringify(obj), p, stringify(val))) : (() => { const o = JSON.parse(JSON.stringify(obj)); p.split('.').reduce((o, k, i, a) => o[k] = (i === a.length - 1 ? val : (o[k] || {})), o); return o; })();
r.has = (obj, p) => _native && _native.hasFn ? _native.hasFn(stringify(obj), p) : p.split('.').every(k => { obj = obj?.[k]; return obj !== undefined; });
r.pick = (obj, paths) => _native && _native.pickFn ? parse(_native.pickFn(stringify(obj), paths)) : paths.reduce((a, k) => { if (obj[k] !== undefined) a[k] = obj[k]; return a; }, {});
r.omit = (obj, paths) => _native && _native.omitFn ? parse(_native.omitFn(stringify(obj), paths)) : Object.keys(obj).filter(k => !paths.includes(k)).reduce((a, k) => { a[k]=obj[k]; return a; }, {});
r.cloneDeep = (obj) => _native && _native.cloneDeepFn ? parse(_native.cloneDeepFn(stringify(obj))) : JSON.parse(JSON.stringify(obj));
r.clone = (obj) => _native && _native.cloneFn ? parse(_native.cloneFn(stringify(obj))) : {...obj};
r.invert = (obj) => _native && _native.invertFn ? parse(_native.invertFn(stringify(obj))) : Object.fromEntries(Object.entries(obj).map(([k,v]) => [v,k]));
r.merge = (obj, ...sources) => _native && _native.mergeFn ? parse(_native.mergeFn(stringify(obj), sources.map(s => stringify(s)))) : Object.assign({}, obj, ...sources);
r.assign = (obj, ...sources) => _native && _native.assignFn ? parse(_native.assignFn(stringify(obj), sources.map(s => stringify(s)))) : Object.assign({}, obj, ...sources);

r.default = r;
r._native = _native;

module.exports = r;
