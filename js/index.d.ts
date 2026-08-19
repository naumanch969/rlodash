// Type definitions for rlodash - Rust-powered lodash
// Project: https://github.com/naumanch969/rlodash
// Definitions by: Nauman Chaudhry <naumanchaudhry@gmail.com>

declare namespace RLodash {
  // Array methods
  function uniq<T>(array: T[]): T[];
  function chunk<T>(array: T[], size?: number): T[][];
  function flatten<T>(array: T[]): T[];
  function flattenDeep<T>(array: T[]): T[];
  function flattenDepth<T>(array: T[], depth?: number): T[];
  function compact<T>(array: (T | null | undefined | false | 0 | '')[]): T[];
  function head<T>(array: T[]): T | undefined;
  function last<T>(array: T[]): T | undefined;
  function tail<T>(array: T[]): T[];
  function initial<T>(array: T[]): T[];
  function nth<T>(array: T[], n?: number): T | undefined;
  function slice<T>(array: T[], start?: number, end?: number): T[];
  function take<T>(array: T[], n?: number): T[];
  function takeRight<T>(array: T[], n?: number): T[];
  function drop<T>(array: T[], n?: number): T[];
  function dropRight<T>(array: T[], n?: number): T[];
  function reverse<T>(array: T[]): T[];
  function sortBy<T>(array: T[], iteratee?: (item: T) => any): T[];
  function sortedIndex<T>(array: T[], value: T): number;
  function sortedLastIndex<T>(array: T[], value: T): number;
  function sortedUniq<T>(array: T[]): T[];
  function zipObject(props: string[], values: any[]): Record<string, any>;
  function fromPairs(pairs: [string, any][]): Record<string, any>;
  function difference<T>(array: T[], values: T[]): T[];
  function union<T>(...arrays: T[][]): T[];
  function intersection<T>(...arrays: T[][]): T[];
  function xor<T>(...arrays: T[][]): T[];
  function without<T>(array: T[], ...values: T[]): T[];
  function unzip<T>(array: T[][]): T[][];

  // Lang / type checking
  function isEqual(value: any, other: any): boolean;
  function isMatch(object: any, source: any): boolean;
  function isArray(value: any): boolean;
  function isBoolean(value: any): boolean;
  function isDate(value: any): boolean;
  function isEmpty(value: any): boolean;
  function isError(value: any): boolean;
  function isFunction(value: any): boolean;
  function isInteger(value: any): boolean;
  function isMap(value: any): boolean;
  function isNaN(value: any): boolean;
  function isNull(value: any): boolean;
  function isNumber(value: any): boolean;
  function isObject(value: any): boolean;
  function isObjectLike(value: any): boolean;
  function isPlainObject(value: any): boolean;
  function isRegExp(value: any): boolean;
  function isSet(value: any): boolean;
  function isString(value: any): boolean;
  function isSymbol(value: any): boolean;
  function isUndefined(value: any): boolean;
  function isWeakMap(value: any): boolean;
  function isWeakSet(value: any): boolean;
  function isSafeInteger(value: any): boolean;
  function isFinite(value: any): boolean;
  function isArguments(value: any): boolean;
  function isArrayLike(value: any): boolean;
  function isArrayLikeObject(value: any): boolean;
  function isNil(value: any): boolean;

  // Object methods
  function keys<T>(object: T): string[];
  function values<T>(object: T): any[];
  function get(object: any, path: string, defaultValue?: any): any;
  function set(object: any, path: string, value: any): any;
  function has(object: any, path: string): boolean;
  function pick<T extends object>(object: T, paths: (keyof T)[]): Partial<T>;
  function omit<T extends object>(object: T, paths: (keyof T)[]): Omit<T, keyof T>;
  function cloneDeep<T>(value: T): T;
  function clone<T>(value: T): T;
  function invert<T extends Record<string, string|number>>(object: T): Record<string, string>;
  function merge<T>(object: T, ...sources: any[]): T;
  function assign<T>(object: T, ...sources: any[]): T;

  // Internal
  const _native: any | null;
}

declare const r: RLodash;
export = r;
export as namespace r;
