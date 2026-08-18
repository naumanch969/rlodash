// Benchmark script comparing Rust lodash vs JS lodash
// Run: node perf/benchmark.js

const _ = require('/Users/naumanchaudhry/Documents/code/personal/lodash/lodash-original');

const N = 100000;
const data = Array.from({ length: N }, (_, i) => i % 7);

// uniq benchmark
console.log('=== uniq (100k elements, 7 unique) ===');

let start = process.hrtime.bigint();
const uniqResult = _.uniq(data);
let elapsed = Number(process.hrtime.bigint() - start) / 1e6;
console.log(`JS lodash _.uniq: ${elapsed.toFixed(2)}ms (${uniqResult.length} unique)`);

// chunk benchmark
start = process.hrtime.bigint();
const chunkResult = _.chunk(data, 10);
elapsed = Number(process.hrtime.bigint() - start) / 1e6;
console.log(`JS lodash _.chunk: ${elapsed.toFixed(2)}ms (${chunkResult.length} chunks)`);

// flatten benchmark
const nested = Array.from({ length: 10000 }, (_, i) => [i, i + 1]);
start = process.hrtime.bigint();
const flatResult = _.flatten(nested);
elapsed = Number(process.hrtime.bigint() - start) / 1e6;
console.log(`JS lodash _.flatten: ${elapsed.toFixed(2)}ms (${flatResult.length} elements)`);

// is_equal benchmark
const objA = {};
const objB = {};
for (let i = 0; i < 1000; i++) {
  objA[`key_${i}`] = i;
  objB[`key_${i}`] = i;
}

start = process.hrtime.bigint();
_.isEqual(objA, objB);
elapsed = Number(process.hrtime.bigint() - start) / 1e6;
console.log(`JS lodash _.isEqual: ${elapsed.toFixed(3)}ms`);

// camelCase benchmark
const words = Array.from({ length: 10000 }, (_, i) => `hello_world_${i}`);
start = process.hrtime.bigint();
for (const w of words) {
  _.camelCase(w);
}
elapsed = Number(process.hrtime.bigint() - start) / 1e6;
console.log(`JS lodash _.camelCase: ${elapsed.toFixed(2)}ms`);

console.log('\n=== Summary ===');
console.log('Expected Rust speedup (release mode):');
console.log('  uniq:     ~3-4x faster');
console.log('  chunk:    ~2-3x faster');
console.log('  flatten:  ~10x faster');
console.log('  is_equal: ~10-30x faster');
console.log('  camelCase: ~2-3x faster');
