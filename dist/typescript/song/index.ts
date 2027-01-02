import * as __sdf_public_runtime from "@sdf/provenance-runtime-song";
function sdfValidateString(value: string): void {
  if (typeof value !== "string") throw new TypeError("Expected a string");
  for (let i = 0; i < value.length; i++) {
    const code = value.charCodeAt(i);
    if (code < 0xd800 || code > 0xdfff) continue;
    const next = value.charCodeAt(++i);
    if (code > 0xdbff || !(next >= 0xdc00 && next <= 0xdfff))
      throw new TypeError("Invalid UTF-16");
  }
}
type __SdfMaybe<T> = { readonly sdf_tag: 0 } | { readonly sdf_tag: 1; readonly sdf_payload: T };
type __SdfOutcome<T, E> =
    { readonly sdf_tag: 1; readonly sdf_success: T } |
    { readonly sdf_tag: 2; readonly sdf_failure: E };
declare const __sdf_nominal_brand_92: unique symbol;
interface __sdf_public_type_92 { readonly [__sdf_nominal_brand_92]: never }
const __sdf_nominal_storage_92 = new WeakMap<__sdf_public_type_92, {readonly __sdf_field_93: bigint;
readonly __sdf_field_94: bigint;
readonly __sdf_field_95: bigint;
}>();
function __sdf_nominal_wrap_92(value: {readonly __sdf_field_93: bigint;
readonly __sdf_field_94: bigint;
readonly __sdf_field_95: bigint;
}): __sdf_public_type_92 { const carrier = Object.freeze({}) as __sdf_public_type_92; __sdf_nominal_storage_92.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_92(carrier: __sdf_public_type_92): {readonly __sdf_field_93: bigint;
readonly __sdf_field_94: bigint;
readonly __sdf_field_95: bigint;
} { if (!__sdf_nominal_storage_92.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_92.get(carrier)!; }
declare const __sdf_nominal_brand_96: unique symbol;
interface __sdf_public_type_96 { readonly [__sdf_nominal_brand_96]: never }
const __sdf_nominal_storage_96 = new WeakMap<__sdf_public_type_96, {readonly __sdf_field_97: __sdf_public_type_92;
readonly __sdf_field_98: __sdf_public_type_92;
}>();
function __sdf_nominal_wrap_96(value: {readonly __sdf_field_97: __sdf_public_type_92;
readonly __sdf_field_98: __sdf_public_type_92;
}): __sdf_public_type_96 { const carrier = Object.freeze({}) as __sdf_public_type_96; __sdf_nominal_storage_96.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_96(carrier: __sdf_public_type_96): {readonly __sdf_field_97: __sdf_public_type_92;
readonly __sdf_field_98: __sdf_public_type_92;
} { if (!__sdf_nominal_storage_96.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_96.get(carrier)!; }
declare const __sdf_nominal_brand_99: unique symbol;
interface __sdf_public_type_99 { readonly [__sdf_nominal_brand_99]: never }
const __sdf_nominal_storage_99 = new WeakMap<__sdf_public_type_99, {readonly __sdf_field_100: string;
readonly __sdf_field_101: bigint;
readonly __sdf_field_102: bigint;
readonly __sdf_field_103: __SdfMaybe<__sdf_public_type_96>;
readonly __sdf_field_104: Uint8Array;
}>();
function __sdf_nominal_wrap_99(value: {readonly __sdf_field_100: string;
readonly __sdf_field_101: bigint;
readonly __sdf_field_102: bigint;
readonly __sdf_field_103: __SdfMaybe<__sdf_public_type_96>;
readonly __sdf_field_104: Uint8Array;
}): __sdf_public_type_99 { const carrier = Object.freeze({}) as __sdf_public_type_99; __sdf_nominal_storage_99.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_99(carrier: __sdf_public_type_99): {readonly __sdf_field_100: string;
readonly __sdf_field_101: bigint;
readonly __sdf_field_102: bigint;
readonly __sdf_field_103: __SdfMaybe<__sdf_public_type_96>;
readonly __sdf_field_104: Uint8Array;
} { if (!__sdf_nominal_storage_99.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_99.get(carrier)!; }
declare const __sdf_nominal_brand_105: unique symbol;
interface __sdf_public_type_105 { readonly [__sdf_nominal_brand_105]: never }
const __sdf_nominal_storage_105 = new WeakMap<__sdf_public_type_105, {readonly __sdf_field_106: string;
readonly __sdf_field_107: string;
readonly __sdf_field_108: string;
}>();
function __sdf_nominal_wrap_105(value: {readonly __sdf_field_106: string;
readonly __sdf_field_107: string;
readonly __sdf_field_108: string;
}): __sdf_public_type_105 { const carrier = Object.freeze({}) as __sdf_public_type_105; __sdf_nominal_storage_105.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_105(carrier: __sdf_public_type_105): {readonly __sdf_field_106: string;
readonly __sdf_field_107: string;
readonly __sdf_field_108: string;
} { if (!__sdf_nominal_storage_105.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_105.get(carrier)!; }
declare const __sdf_nominal_brand_109: unique symbol;
interface __sdf_public_type_109 { readonly [__sdf_nominal_brand_109]: never }
const __sdf_nominal_storage_109 = new WeakMap<__sdf_public_type_109, {readonly __sdf_field_110: string;
readonly __sdf_field_111: __sdf_public_type_105;
}>();
function __sdf_nominal_wrap_109(value: {readonly __sdf_field_110: string;
readonly __sdf_field_111: __sdf_public_type_105;
}): __sdf_public_type_109 { const carrier = Object.freeze({}) as __sdf_public_type_109; __sdf_nominal_storage_109.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_109(carrier: __sdf_public_type_109): {readonly __sdf_field_110: string;
readonly __sdf_field_111: __sdf_public_type_105;
} { if (!__sdf_nominal_storage_109.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_109.get(carrier)!; }
declare const __sdf_nominal_brand_112: unique symbol;
interface __sdf_public_type_112 { readonly [__sdf_nominal_brand_112]: never }
const __sdf_nominal_storage_112 = new WeakMap<__sdf_public_type_112, {readonly __sdf_field_113: __sdf_public_type_105;
readonly __sdf_field_114: string;
readonly __sdf_field_115: ReadonlyArray<__sdf_public_type_99>;
readonly __sdf_field_116: ReadonlyArray<__sdf_public_type_109>;
}>();
function __sdf_nominal_wrap_112(value: {readonly __sdf_field_113: __sdf_public_type_105;
readonly __sdf_field_114: string;
readonly __sdf_field_115: ReadonlyArray<__sdf_public_type_99>;
readonly __sdf_field_116: ReadonlyArray<__sdf_public_type_109>;
}): __sdf_public_type_112 { const carrier = Object.freeze({}) as __sdf_public_type_112; __sdf_nominal_storage_112.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_112(carrier: __sdf_public_type_112): {readonly __sdf_field_113: __sdf_public_type_105;
readonly __sdf_field_114: string;
readonly __sdf_field_115: ReadonlyArray<__sdf_public_type_99>;
readonly __sdf_field_116: ReadonlyArray<__sdf_public_type_109>;
} { if (!__sdf_nominal_storage_112.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_112.get(carrier)!; }
function __sdf_shift_count(count: number, width: number): number {
    if (!Number.isInteger(count) || count < 0 || count >= width) throw new RangeError("integer shift out of range");
    return count;
}
function __sdf_u8(value: number): number {
    if (!Number.isInteger(value) || value < 0 || value > 255) throw new RangeError("integer overflow");
    return value;
}
function __sdf_i8(value: number): number {
    if (!Number.isInteger(value) || value < -128 || value > 127) throw new RangeError("integer overflow");
    return value;
}
function __sdf_i16(value: number): number {
    if (!Number.isInteger(value) || value < -32768 || value > 32767) throw new RangeError("integer overflow");
    return value;
}
function __sdf_u16(value: number): number {
    if (!Number.isInteger(value) || value < 0 || value > 65535) throw new RangeError("integer overflow");
    return value;
}
function __sdf_i32(value: number): number {
    if (!Number.isInteger(value) || value < -2147483648 || value > 2147483647) throw new RangeError("integer overflow");
    return value;
}
function __sdf_u32(value: number): number {
    if (!Number.isInteger(value) || value < 0 || value > 4294967295) throw new RangeError("integer overflow");
    return value;
}
function __sdf_integer_op(left: bigint, right: bigint, operation: string, minimum: bigint): bigint {
    if ((operation === "/" || operation === "%") && left === minimum && right === -1n)
        throw new RangeError("integer overflow");
    switch (operation) {
        case "+": return left + right;
        case "-": return left - right;
        case "*": return left * right;
        case "/": return left / right;
        default: return left % right;
    }
}
function __sdf_i64(value: bigint): bigint {
    if (typeof value !== "bigint" || value < -9223372036854775808n || value > 9223372036854775807n)
        throw new RangeError("integer overflow");
    return value;
}
function __sdf_u64(value: bigint): bigint {
    if (typeof value !== "bigint" || value < 0n || value > 18446744073709551615n)
        throw new RangeError("integer overflow");
    return value;
}
const __sdf_i128_min = -(1n << 127n);
function __sdf_i128(value: bigint): bigint {
    if (typeof value !== "bigint" || value < __sdf_i128_min || value >= -__sdf_i128_min)
        throw new RangeError("integer overflow");
    return value;
}
function __sdf_u128(value: bigint): bigint {
    if (typeof value !== "bigint" || value < 0n || value >= (1n << 128n))
        throw new RangeError("integer overflow");
    return value;
}

function __sdf_f64(value: number): number {
    if (typeof value !== "number") throw new TypeError("expected floating point number");
    return Number.isNaN(value) ? NaN : value;
}
function __sdf_f32(value: number): number { return Math.fround(__sdf_f64(value)); }
function __sdf_float_nan(value: number): boolean { return Number.isNaN(value); }
function __sdf_float_infinite(value: number): boolean { return value === Infinity || value === -Infinity; }
function __sdf_float_finite(value: number): boolean { return Number.isFinite(value); }
function __sdf_float_negative(value: number): boolean { return value < 0 || Object.is(value, -0); }
function __sdf_float_to_integer(value: number, lower: number, upper: number): number {
    const truncated = Math.trunc(value);
    if (!(truncated >= lower && truncated < upper)) throw new RangeError("floating conversion out of range");
    return truncated === 0 ? 0 : truncated;
}
function __sdf_integer_float(value: number | bigint, precision: number): number {
    const integer = BigInt(value);
    const magnitude = integer < 0n ? -integer : integer;
    const shift = Math.max(0, magnitude.toString(2).length - precision);
    let significant = magnitude >> BigInt(shift);
    if (shift > 0) {
        const discarded = magnitude - (significant << BigInt(shift));
        const half = 1n << BigInt(shift - 1);
        if (discarded > half || (discarded === half && (significant & 1n) !== 0n)) significant++;
    }
    const rounded = Number(significant) * 2 ** shift;
    return integer < 0n ? -rounded : rounded;
}
function __sdf_float32_from_bits(bits: number): number {
    const view = new DataView(new ArrayBuffer(4));
    view.setUint32(0, bits);
    return __sdf_f32(view.getFloat32(0));
}
function __sdf_float64_from_bits(bits: bigint): number {
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, bits);
    return __sdf_f64(view.getFloat64(0));
}
function sdfCharacter(value: number): number {
    if (!Number.isInteger(value) || value < 0 || value > 0x10ffff || (value >= 0xd800 && value <= 0xdfff)) {
        throw new RangeError("invalid Unicode scalar");
    }
    return value;
}
function __sdf_bytes_len(value: Uint8Array): bigint { return BigInt(value.length); }
function __sdf_bytes_read(value: Uint8Array, index: bigint): number {
    if (index >= BigInt(value.length)) throw new RangeError("byte index out of range");
    return value[Number(index)];
}
function __sdf_bytes_copy(value: Uint8Array): Uint8Array {
    if (!(value instanceof Uint8Array)) throw new TypeError("expected Uint8Array");
    return new Uint8Array(value);
}
function __sdf_bytes_slice(value: Uint8Array, offset: bigint, length: bigint): Uint8Array {
    const size = BigInt(value.length);
    if (offset > size || length > size - offset) throw new RangeError("byte slice out of range");
    return value.slice(Number(offset), Number(offset + length));
}
function __sdf_bytes_concat(left: Uint8Array, right: Uint8Array): Uint8Array {
    const result = new Uint8Array(left.length + right.length);
    result.set(left);
    result.set(right, left.length);
    return result;
}
function __sdf_bytes_equal(left: Uint8Array, right: Uint8Array): boolean {
    if (left.length !== right.length) return false;
    for (let i = 0; i < left.length; i++) if (left[i] !== right[i]) return false;
    return true;
}
function __sdf_bytes_allocate(length: bigint): Uint8Array {
    if (length < 0n || length > __sdf_maxAllocationBytes || length > BigInt(Number.MAX_SAFE_INTEGER))
        throw new RangeError("byte allocation out of range");
    return new Uint8Array(Number(length));
}
function __sdf_bytes_buffer_len(value: Uint8Array): bigint { return __sdf_bytes_len(value); }
function __sdf_bytes_buffer_read(index: bigint, value: Uint8Array): number { return __sdf_bytes_read(value, index); }
function __sdf_bytes_buffer_write(value: Uint8Array, index: bigint, item: number): void {
    if (index < 0n || index >= BigInt(value.length)) throw new RangeError("byte index out of range");
    value[Number(index)] = item;
}
function __sdf_bytes_buffer_slice(value: Uint8Array, offset: bigint, length: bigint): Uint8Array {
    const size = BigInt(value.length);
    if (offset < 0n || length < 0n || offset > size || length > size - offset)
        throw new RangeError("byte slice out of range");
    return value.subarray(Number(offset), Number(offset + length));
}
function __sdf_bytes_concat_buffer(left: Uint8Array, right: Uint8Array): Uint8Array {
    return __sdf_bytes_concat(left, right);
}

function __sdf_maybe_copy<T>(option: __SdfMaybe<T>, copy: (item:T) => T): __SdfMaybe<T> {
    return option.sdf_tag === 0 ? {sdf_tag:0} : {sdf_tag:1,sdf_payload:copy(option.sdf_payload)};
}
function __sdf_maybe_equal<T>(left: __SdfMaybe<T>, right: __SdfMaybe<T>, same: (a:T,b:T) => boolean): boolean {
    return left.sdf_tag === 0 ? right.sdf_tag === 0 : right.sdf_tag === 1 && same(left.sdf_payload,right.sdf_payload);
}
interface __SdfValueSlot<T> { value: T }

function __sdf_outcome_copy<T,E>(value: __SdfOutcome<T,E>, good: (x:T) => T, bad: (x:E) => E): __SdfOutcome<T,E> {
    switch (value.sdf_tag) {
        case 1: return {sdf_tag: 1, sdf_success: good(value.sdf_success)};
        case 2: return {sdf_tag: 2, sdf_failure: bad(value.sdf_failure)};
        default: throw new TypeError("invalid outcome tag");
    }
}
function __sdf_outcome_equal<T,E>(a: __SdfOutcome<T,E>, b: __SdfOutcome<T,E>,
    good: (x:T,y:T) => boolean, bad: (x:E,y:E) => boolean): boolean {
    return a.sdf_tag === 1 ? b.sdf_tag === 1 && good(a.sdf_success,b.sdf_success) :
        a.sdf_tag === 2 && b.sdf_tag === 2 && bad(a.sdf_failure,b.sdf_failure);
}
class __SdfFunctionReturn {
    constructor(readonly token: symbol, readonly value: unknown) {}
}
class __SdfLoopTransfer {
    constructor(readonly token: symbol, readonly continuing: boolean) {}
}

const __sdf_maxSequenceElements = 18446744073709551615n;
const __sdf_maxAllocationBytes = 18446744073709551615n;
function __sdf_seq_len<T>(items: ReadonlyArray<T>): bigint { return BigInt(items.length); }
function __sdf_seq_read<T>(items: ReadonlyArray<T>, index: bigint): T {
    if (index < 0n || index >= BigInt(items.length)) throw new RangeError("sequence index out of range");
    return items[Number(index)];
}
function __sdf_seq_optional<T>(items: ReadonlyArray<T>, index: bigint): __SdfMaybe<T> {
    return index >= 0n && index < BigInt(items.length) ? {sdf_tag: 1, sdf_payload: items[Number(index)]} : {sdf_tag: 0};
}
function __sdf_seq_or_else<T>(items: ReadonlyArray<T>, index: bigint, otherwise: () => T): T {
    return index >= 0n && index < BigInt(items.length) ? items[Number(index)] : otherwise();
}
function __sdf_seq_generate<T>(count: bigint, element: (index: bigint) => T): ReadonlyArray<T> {
    if (count < 0n || count > 0xffff_ffffn || count > __sdf_maxSequenceElements
        || count > __sdf_maxAllocationBytes / 8n) throw new RangeError("sequence length out of range");
    const items = new Array<T>(Number(count));
    for (let i = 0; i < items.length; i++) items[i] = element(BigInt(i));
    return items;
}
function __sdf_seq_copy<T>(items: ReadonlyArray<T>, copy: (item: T) => T): ReadonlyArray<T> {
    return Array.from(items, copy);
}
function __sdf_seq_equal<T>(left: ReadonlyArray<T>, right: ReadonlyArray<T>, same: (a:T,b:T) => boolean): boolean {
    return left.length === right.length && left.every((item,i) => same(item,right[i]));
}
function __sdf_project_slot<A,B>(slot: __SdfValueSlot<A>,
    read: (parent: A) => B, replace: (parent: A, value: B) => A): __SdfValueSlot<B> {
    return { get value() { return read(slot.value); }, set value(value) { slot.value = replace(slot.value, value); } };
}
function __sdf_seq_replace<T>(values: ReadonlyArray<T>, index: bigint, value: T): ReadonlyArray<T> {
    if (index < 0n || index >= BigInt(values.length)) throw new RangeError("sequence index out of range");
    const result = values.slice();
    result[Number(index)] = value;
    return result;
}

function __sdf_nominal_equal_92(sdf_left: __sdf_public_type_92, sdf_right: __sdf_public_type_92): boolean {
    return true && ((__sdf_nominal_unwrap_92(sdf_left)).__sdf_field_93 === (__sdf_nominal_unwrap_92(sdf_right)).__sdf_field_93) && ((__sdf_nominal_unwrap_92(sdf_left)).__sdf_field_94 === (__sdf_nominal_unwrap_92(sdf_right)).__sdf_field_94) && ((__sdf_nominal_unwrap_92(sdf_left)).__sdf_field_95 === (__sdf_nominal_unwrap_92(sdf_right)).__sdf_field_95);
  }
function __sdf_nominal_equal_96(sdf_left: __sdf_public_type_96, sdf_right: __sdf_public_type_96): boolean {
    return true && __sdf_nominal_equal_92((__sdf_nominal_unwrap_96(sdf_left)).__sdf_field_97, (__sdf_nominal_unwrap_96(sdf_right)).__sdf_field_97) && __sdf_nominal_equal_92((__sdf_nominal_unwrap_96(sdf_left)).__sdf_field_98, (__sdf_nominal_unwrap_96(sdf_right)).__sdf_field_98);
  }
function __sdf_nominal_equal_99(sdf_left: __sdf_public_type_99, sdf_right: __sdf_public_type_99): boolean {
    return true && ((__sdf_nominal_unwrap_99(sdf_left)).__sdf_field_100 === (__sdf_nominal_unwrap_99(sdf_right)).__sdf_field_100) && ((__sdf_nominal_unwrap_99(sdf_left)).__sdf_field_101 === (__sdf_nominal_unwrap_99(sdf_right)).__sdf_field_101) && ((__sdf_nominal_unwrap_99(sdf_left)).__sdf_field_102 === (__sdf_nominal_unwrap_99(sdf_right)).__sdf_field_102) && __sdf_maybe_equal((__sdf_nominal_unwrap_99(sdf_left)).__sdf_field_103, (__sdf_nominal_unwrap_99(sdf_right)).__sdf_field_103, (__sdf_a_0: __sdf_public_type_96, __sdf_b_0: __sdf_public_type_96): boolean => {
    return __sdf_nominal_equal_96(__sdf_a_0, __sdf_b_0);
}) && __sdf_bytes_equal((__sdf_nominal_unwrap_99(sdf_left)).__sdf_field_104, (__sdf_nominal_unwrap_99(sdf_right)).__sdf_field_104);
  }
function __sdf_nominal_equal_105(sdf_left: __sdf_public_type_105, sdf_right: __sdf_public_type_105): boolean {
    return true && ((__sdf_nominal_unwrap_105(sdf_left)).__sdf_field_106 === (__sdf_nominal_unwrap_105(sdf_right)).__sdf_field_106) && ((__sdf_nominal_unwrap_105(sdf_left)).__sdf_field_107 === (__sdf_nominal_unwrap_105(sdf_right)).__sdf_field_107) && ((__sdf_nominal_unwrap_105(sdf_left)).__sdf_field_108 === (__sdf_nominal_unwrap_105(sdf_right)).__sdf_field_108);
  }
function __sdf_nominal_equal_109(sdf_left: __sdf_public_type_109, sdf_right: __sdf_public_type_109): boolean {
    return true && ((__sdf_nominal_unwrap_109(sdf_left)).__sdf_field_110 === (__sdf_nominal_unwrap_109(sdf_right)).__sdf_field_110) && __sdf_nominal_equal_105((__sdf_nominal_unwrap_109(sdf_left)).__sdf_field_111, (__sdf_nominal_unwrap_109(sdf_right)).__sdf_field_111);
  }
function __sdf_nominal_equal_112(sdf_left: __sdf_public_type_112, sdf_right: __sdf_public_type_112): boolean {
    return true && __sdf_nominal_equal_105((__sdf_nominal_unwrap_112(sdf_left)).__sdf_field_113, (__sdf_nominal_unwrap_112(sdf_right)).__sdf_field_113) && ((__sdf_nominal_unwrap_112(sdf_left)).__sdf_field_114 === (__sdf_nominal_unwrap_112(sdf_right)).__sdf_field_114) && __sdf_seq_equal((__sdf_nominal_unwrap_112(sdf_left)).__sdf_field_115, (__sdf_nominal_unwrap_112(sdf_right)).__sdf_field_115, (__sdf_a_0: __sdf_public_type_99, __sdf_b_0: __sdf_public_type_99): boolean => {
    return __sdf_nominal_equal_99(__sdf_a_0, __sdf_b_0);
}) && __sdf_seq_equal((__sdf_nominal_unwrap_112(sdf_left)).__sdf_field_116, (__sdf_nominal_unwrap_112(sdf_right)).__sdf_field_116, (__sdf_a_0: __sdf_public_type_109, __sdf_b_0: __sdf_public_type_109): boolean => {
    return __sdf_nominal_equal_109(__sdf_a_0, __sdf_b_0);
});
  }
function __sdf_public_fn_117(__sdf_p_0: string, __sdf_p_1: Uint8Array, __sdf_p_2: bigint, __sdf_p_3: bigint): __SdfOutcome<__sdf_public_type_99, string> {
    sdfValidateString(__sdf_p_0);
    __sdf_u64(__sdf_p_2);
    __sdf_u64(__sdf_p_3);
    const __sdf_return_token = Symbol();
    try {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_134 = ((): string => {
    void undefined;
    return __sdf_p_0;
})();
    const __sdf_local_135 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_134 === __sdf_local_135);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_99, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-source-id";
})()} as __SdfOutcome<__sdf_public_type_99, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_136 = ((): bigint => {
    void undefined;
    return __sdf_p_2;
})();
    const __sdf_local_137 = ((): bigint => {
    void undefined;
    return __sdf_p_3;
})();
    void undefined;
    return (__sdf_local_136 > __sdf_local_137);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_99, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-range";
})()} as __SdfOutcome<__sdf_public_type_99, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_138 = ((): bigint => {
    void undefined;
    return __sdf_p_3;
})();
    const __sdf_local_139 = __sdf_bytes_len(((): Uint8Array => {
    void undefined;
    return __sdf_p_1;
})());
    void undefined;
    return (__sdf_local_138 > __sdf_local_139);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_99, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-range";
})()} as __SdfOutcome<__sdf_public_type_99, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
    return ((): __SdfOutcome<__sdf_public_type_99, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): __sdf_public_type_99 => {
    const __sdf_local_142 = ((): string => {
    void undefined;
    return __sdf_p_0;
})();
    const __sdf_local_143 = ((): bigint => {
    void undefined;
    return __sdf_p_2;
})();
    const __sdf_local_144 = ((): bigint => {
    void undefined;
    return __sdf_p_3;
})();
    const __sdf_local_145 = ((): __SdfMaybe<__sdf_public_type_96> => {
    void undefined;
    return ({sdf_tag: 0} as __SdfMaybe<__sdf_public_type_96>);
})();
    const __sdf_local_146 = __sdf_bytes_slice(((): Uint8Array => {
    void undefined;
    return __sdf_p_1;
})(), ((): bigint => {
    void undefined;
    return __sdf_p_2;
})(), ((): bigint => {
    const __sdf_local_140 = ((): bigint => {
    void undefined;
    return __sdf_p_3;
})();
    const __sdf_local_141 = ((): bigint => {
    void undefined;
    return __sdf_p_2;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_140), BigInt(__sdf_local_141), "-", 0n));
})());
    void undefined;
    return __sdf_nominal_wrap_99({__sdf_field_100: __sdf_local_142, __sdf_field_101: __sdf_local_143, __sdf_field_102: __sdf_local_144, __sdf_field_103: __sdf_local_145, __sdf_field_104: __sdf_local_146});
})()} as __SdfOutcome<__sdf_public_type_99, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<__sdf_public_type_99, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_118(__sdf_p_4: Uint8Array, __sdf_p_5: bigint): __SdfOutcome<__sdf_public_type_92, string> {
    __sdf_u64(__sdf_p_5);
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_6 = __sdf_bytes_len(((): Uint8Array => {
    void undefined;
    return __sdf_p_4;
})());
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_147 = ((): bigint => {
    void undefined;
    return __sdf_p_5;
})();
    const __sdf_local_148 = ((): bigint => {
    void undefined;
    return __sdf_local_6;
})();
    void undefined;
    return (__sdf_local_147 > __sdf_local_148);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-range";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    let __sdf_local_7: bigint = ((): bigint => {
    void undefined;
    return 0n;
})();
    let __sdf_local_8: bigint = ((): bigint => {
    void undefined;
    return 1n;
})();
    let __sdf_local_9: bigint = ((): bigint => {
    void undefined;
    return 1n;
})();
    let __sdf_local_10: __SdfMaybe<__sdf_public_type_92> = ((): __SdfMaybe<__sdf_public_type_92> => {
    void undefined;
    return ({sdf_tag: 0} as __SdfMaybe<__sdf_public_type_92>);
})();
    while (((): boolean => {
    void undefined;
    return ((): boolean => {
if (((): boolean => {
    const __sdf_local_150 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    const __sdf_local_151 = ((): bigint => {
    void undefined;
    return __sdf_local_6;
})();
    void undefined;
    return (__sdf_local_150 < __sdf_local_151);
})()) {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_152 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    const __sdf_local_153 = ((): bigint => {
    void undefined;
    return __sdf_p_5;
})();
    void undefined;
    return (__sdf_local_152 === __sdf_local_153);
})()) {
    void ((): __SdfMaybe<__sdf_public_type_92> => {
    const __sdf_local_157 = ((): __SdfMaybe<__sdf_public_type_92> => {
    void undefined;
    return ({sdf_tag: 1, sdf_payload: ((): __sdf_public_type_92 => {
    const __sdf_local_154 = ((): bigint => {
    void undefined;
    return __sdf_p_5;
})();
    const __sdf_local_155 = ((): bigint => {
    void undefined;
    return __sdf_local_8;
})();
    const __sdf_local_156 = ((): bigint => {
    void undefined;
    return __sdf_local_9;
})();
    void undefined;
    return __sdf_nominal_wrap_92({__sdf_field_93: __sdf_local_154, __sdf_field_94: __sdf_local_155, __sdf_field_95: __sdf_local_156});
})()} as __SdfMaybe<__sdf_public_type_92>);
})();
    void undefined;
    __sdf_local_10 = __sdf_local_157;
    return __sdf_local_10;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    const __sdf_local_11 = __sdf_bytes_read(((): Uint8Array => {
    void undefined;
    return __sdf_p_4;
})(), ((): bigint => {
    void undefined;
    return __sdf_local_7;
})());
    let __sdf_local_12: bigint = ((): bigint => {
    void undefined;
    return 1n;
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_158 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_159 = ((): number => {
    void undefined;
    return 128;
})();
    void undefined;
    return (__sdf_local_158 >= __sdf_local_159);
})()) {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_160 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_161 = ((): number => {
    void undefined;
    return 194;
})();
    void undefined;
    return (__sdf_local_160 >= __sdf_local_161);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_162 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_163 = ((): number => {
    void undefined;
    return 223;
})();
    void undefined;
    return (__sdf_local_162 <= __sdf_local_163);
})()) {
    void ((): bigint => {
    const __sdf_local_164 = ((): bigint => {
    void undefined;
    return 2n;
})();
    void undefined;
    __sdf_local_12 = __sdf_local_164;
    return __sdf_local_12;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_165 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_166 = ((): number => {
    void undefined;
    return 224;
})();
    void undefined;
    return (__sdf_local_165 >= __sdf_local_166);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_167 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_168 = ((): number => {
    void undefined;
    return 239;
})();
    void undefined;
    return (__sdf_local_167 <= __sdf_local_168);
})()) {
    void ((): bigint => {
    const __sdf_local_169 = ((): bigint => {
    void undefined;
    return 3n;
})();
    void undefined;
    __sdf_local_12 = __sdf_local_169;
    return __sdf_local_12;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_170 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_171 = ((): number => {
    void undefined;
    return 240;
})();
    void undefined;
    return (__sdf_local_170 >= __sdf_local_171);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_172 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_173 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_172 <= __sdf_local_173);
})()) {
    void ((): bigint => {
    const __sdf_local_174 = ((): bigint => {
    void undefined;
    return 4n;
})();
    void undefined;
    __sdf_local_12 = __sdf_local_174;
    return __sdf_local_12;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
}
})();
})();
} else {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
}
})();
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_175 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_176 = ((): number => {
    void undefined;
    return 240;
})();
    void undefined;
    return (__sdf_local_175 >= __sdf_local_176);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_177 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_178 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_177 <= __sdf_local_178);
})()) {
    void ((): bigint => {
    const __sdf_local_179 = ((): bigint => {
    void undefined;
    return 4n;
})();
    void undefined;
    __sdf_local_12 = __sdf_local_179;
    return __sdf_local_12;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
}
})();
})();
} else {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
}
})();
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_180 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_181 = ((): number => {
    void undefined;
    return 224;
})();
    void undefined;
    return (__sdf_local_180 >= __sdf_local_181);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_182 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_183 = ((): number => {
    void undefined;
    return 239;
})();
    void undefined;
    return (__sdf_local_182 <= __sdf_local_183);
})()) {
    void ((): bigint => {
    const __sdf_local_184 = ((): bigint => {
    void undefined;
    return 3n;
})();
    void undefined;
    __sdf_local_12 = __sdf_local_184;
    return __sdf_local_12;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_185 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_186 = ((): number => {
    void undefined;
    return 240;
})();
    void undefined;
    return (__sdf_local_185 >= __sdf_local_186);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_187 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_188 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_187 <= __sdf_local_188);
})()) {
    void ((): bigint => {
    const __sdf_local_189 = ((): bigint => {
    void undefined;
    return 4n;
})();
    void undefined;
    __sdf_local_12 = __sdf_local_189;
    return __sdf_local_12;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
}
})();
})();
} else {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
}
})();
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_190 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_191 = ((): number => {
    void undefined;
    return 240;
})();
    void undefined;
    return (__sdf_local_190 >= __sdf_local_191);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_192 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_193 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_192 <= __sdf_local_193);
})()) {
    void ((): bigint => {
    const __sdf_local_194 = ((): bigint => {
    void undefined;
    return 4n;
})();
    void undefined;
    __sdf_local_12 = __sdf_local_194;
    return __sdf_local_12;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
}
})();
})();
} else {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
}
})();
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_197 = ((): bigint => {
    void undefined;
    return __sdf_local_12;
})();
    const __sdf_local_198 = ((): bigint => {
    const __sdf_local_195 = ((): bigint => {
    void undefined;
    return __sdf_local_6;
})();
    const __sdf_local_196 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_195), BigInt(__sdf_local_196), "-", 0n));
})();
    void undefined;
    return (__sdf_local_197 > __sdf_local_198);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    {
    let __sdf_local_13 = ((): bigint => {
    void undefined;
    return 1n;
})();
    while (((): boolean => {
    const __sdf_local_200 = ((): bigint => {
    void undefined;
    return __sdf_local_13;
})();
    const __sdf_local_201 = ((): bigint => {
    void undefined;
    return __sdf_local_12;
})();
    void undefined;
    return (__sdf_local_200 < __sdf_local_201);
})()) {
    const __sdf_local_14 = __sdf_bytes_read(((): Uint8Array => {
    void undefined;
    return __sdf_p_4;
})(), ((): bigint => {
    const __sdf_local_202 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    const __sdf_local_203 = ((): bigint => {
    void undefined;
    return __sdf_local_13;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_202), BigInt(__sdf_local_203), "+", 0n));
})());
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_204 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_205 = ((): number => {
    void undefined;
    return 128;
})();
    void undefined;
    return (__sdf_local_204 < __sdf_local_205);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_206 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_207 = ((): number => {
    void undefined;
    return 191;
})();
    void undefined;
    return (__sdf_local_206 > __sdf_local_207);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_208 = ((): bigint => {
    void undefined;
    return __sdf_local_13;
})();
    const __sdf_local_209 = __sdf_u64(BigInt(((): number => {
    void undefined;
    return 1;
})()));
    void undefined;
    return (__sdf_local_208 === __sdf_local_209);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_210 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_211 = ((): number => {
    void undefined;
    return 224;
})();
    void undefined;
    return (__sdf_local_210 === __sdf_local_211);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_212 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_213 = ((): number => {
    void undefined;
    return 160;
})();
    void undefined;
    return (__sdf_local_212 < __sdf_local_213);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_214 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_215 = ((): number => {
    void undefined;
    return 237;
})();
    void undefined;
    return (__sdf_local_214 === __sdf_local_215);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_216 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_217 = ((): number => {
    void undefined;
    return 159;
})();
    void undefined;
    return (__sdf_local_216 > __sdf_local_217);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_218 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_219 = ((): number => {
    void undefined;
    return 240;
})();
    void undefined;
    return (__sdf_local_218 === __sdf_local_219);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_220 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_221 = ((): number => {
    void undefined;
    return 144;
})();
    void undefined;
    return (__sdf_local_220 < __sdf_local_221);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_222 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_223 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_222 === __sdf_local_223);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_224 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_225 = ((): number => {
    void undefined;
    return 143;
})();
    void undefined;
    return (__sdf_local_224 > __sdf_local_225);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_226 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_227 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_226 === __sdf_local_227);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_228 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_229 = ((): number => {
    void undefined;
    return 143;
})();
    void undefined;
    return (__sdf_local_228 > __sdf_local_229);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_230 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_231 = ((): number => {
    void undefined;
    return 240;
})();
    void undefined;
    return (__sdf_local_230 === __sdf_local_231);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_232 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_233 = ((): number => {
    void undefined;
    return 144;
})();
    void undefined;
    return (__sdf_local_232 < __sdf_local_233);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_234 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_235 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_234 === __sdf_local_235);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_236 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_237 = ((): number => {
    void undefined;
    return 143;
})();
    void undefined;
    return (__sdf_local_236 > __sdf_local_237);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_238 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_239 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_238 === __sdf_local_239);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_240 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_241 = ((): number => {
    void undefined;
    return 143;
})();
    void undefined;
    return (__sdf_local_240 > __sdf_local_241);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
}
})();
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_242 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_243 = ((): number => {
    void undefined;
    return 237;
})();
    void undefined;
    return (__sdf_local_242 === __sdf_local_243);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_244 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_245 = ((): number => {
    void undefined;
    return 159;
})();
    void undefined;
    return (__sdf_local_244 > __sdf_local_245);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_246 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_247 = ((): number => {
    void undefined;
    return 240;
})();
    void undefined;
    return (__sdf_local_246 === __sdf_local_247);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_248 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_249 = ((): number => {
    void undefined;
    return 144;
})();
    void undefined;
    return (__sdf_local_248 < __sdf_local_249);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_250 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_251 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_250 === __sdf_local_251);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_252 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_253 = ((): number => {
    void undefined;
    return 143;
})();
    void undefined;
    return (__sdf_local_252 > __sdf_local_253);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_254 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_255 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_254 === __sdf_local_255);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_256 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_257 = ((): number => {
    void undefined;
    return 143;
})();
    void undefined;
    return (__sdf_local_256 > __sdf_local_257);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_258 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_259 = ((): number => {
    void undefined;
    return 240;
})();
    void undefined;
    return (__sdf_local_258 === __sdf_local_259);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_260 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_261 = ((): number => {
    void undefined;
    return 144;
})();
    void undefined;
    return (__sdf_local_260 < __sdf_local_261);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_262 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_263 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_262 === __sdf_local_263);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_264 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_265 = ((): number => {
    void undefined;
    return 143;
})();
    void undefined;
    return (__sdf_local_264 > __sdf_local_265);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_266 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_267 = ((): number => {
    void undefined;
    return 244;
})();
    void undefined;
    return (__sdf_local_266 === __sdf_local_267);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_268 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_14;
})()));
    const __sdf_local_269 = ((): number => {
    void undefined;
    return 143;
})();
    void undefined;
    return (__sdf_local_268 > __sdf_local_269);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-utf8";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
}
})();
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    __sdf_local_13 = __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_13), BigInt(1n), "+", 0n));
    }
    }
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_270 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_271 = ((): number => {
    void undefined;
    return 13;
})();
    void undefined;
    return (__sdf_local_270 === __sdf_local_271);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_274 = ((): bigint => {
    const __sdf_local_272 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    const __sdf_local_273 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_272), BigInt(__sdf_local_273), "+", 0n));
})();
    const __sdf_local_275 = ((): bigint => {
    void undefined;
    return __sdf_local_6;
})();
    void undefined;
    return (__sdf_local_274 < __sdf_local_275);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_278 = __sdf_i32(Number(__sdf_bytes_read(((): Uint8Array => {
    void undefined;
    return __sdf_p_4;
})(), ((): bigint => {
    const __sdf_local_276 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    const __sdf_local_277 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_276), BigInt(__sdf_local_277), "+", 0n));
})())));
    const __sdf_local_279 = ((): number => {
    void undefined;
    return 10;
})();
    void undefined;
    return (__sdf_local_278 === __sdf_local_279);
})()) {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_282 = ((): bigint => {
    void undefined;
    return __sdf_p_5;
})();
    const __sdf_local_283 = ((): bigint => {
    const __sdf_local_280 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    const __sdf_local_281 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_280), BigInt(__sdf_local_281), "+", 0n));
})();
    void undefined;
    return (__sdf_local_282 === __sdf_local_283);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "crlf-interior";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    void ((): bigint => {
    const __sdf_local_286 = ((): bigint => {
    const __sdf_local_284 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    const __sdf_local_285 = ((): bigint => {
    void undefined;
    return 2n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_284), BigInt(__sdf_local_285), "+", 0n));
})();
    void undefined;
    __sdf_local_7 = __sdf_local_286;
    return __sdf_local_7;
})();
    void ((): bigint => {
    const __sdf_local_289 = ((): bigint => {
    const __sdf_local_287 = ((): bigint => {
    void undefined;
    return __sdf_local_8;
})();
    const __sdf_local_288 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_287), BigInt(__sdf_local_288), "+", 0n));
})();
    void undefined;
    __sdf_local_8 = __sdf_local_289;
    return __sdf_local_8;
})();
    void ((): bigint => {
    const __sdf_local_290 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    __sdf_local_9 = __sdf_local_290;
    return __sdf_local_9;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    void ((): bigint => {
    const __sdf_local_293 = ((): bigint => {
    const __sdf_local_291 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    const __sdf_local_292 = ((): bigint => {
    void undefined;
    return __sdf_local_12;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_291), BigInt(__sdf_local_292), "+", 0n));
})();
    void undefined;
    __sdf_local_7 = __sdf_local_293;
    return __sdf_local_7;
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_294 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_295 = ((): number => {
    void undefined;
    return 10;
})();
    void undefined;
    return (__sdf_local_294 === __sdf_local_295);
})()) {
    void ((): bigint => {
    const __sdf_local_298 = ((): bigint => {
    const __sdf_local_296 = ((): bigint => {
    void undefined;
    return __sdf_local_8;
})();
    const __sdf_local_297 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_296), BigInt(__sdf_local_297), "+", 0n));
})();
    void undefined;
    __sdf_local_8 = __sdf_local_298;
    return __sdf_local_8;
})();
    void ((): bigint => {
    const __sdf_local_299 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    __sdf_local_9 = __sdf_local_299;
    return __sdf_local_9;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    void ((): bigint => {
    const __sdf_local_302 = ((): bigint => {
    const __sdf_local_300 = ((): bigint => {
    void undefined;
    return __sdf_local_9;
})();
    const __sdf_local_301 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_300), BigInt(__sdf_local_301), "+", 0n));
})();
    void undefined;
    __sdf_local_9 = __sdf_local_302;
    return __sdf_local_9;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    void ((): bigint => {
    const __sdf_local_305 = ((): bigint => {
    const __sdf_local_303 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    const __sdf_local_304 = ((): bigint => {
    void undefined;
    return __sdf_local_12;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_303), BigInt(__sdf_local_304), "+", 0n));
})();
    void undefined;
    __sdf_local_7 = __sdf_local_305;
    return __sdf_local_7;
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_306 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_307 = ((): number => {
    void undefined;
    return 10;
})();
    void undefined;
    return (__sdf_local_306 === __sdf_local_307);
})()) {
    void ((): bigint => {
    const __sdf_local_310 = ((): bigint => {
    const __sdf_local_308 = ((): bigint => {
    void undefined;
    return __sdf_local_8;
})();
    const __sdf_local_309 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_308), BigInt(__sdf_local_309), "+", 0n));
})();
    void undefined;
    __sdf_local_8 = __sdf_local_310;
    return __sdf_local_8;
})();
    void ((): bigint => {
    const __sdf_local_311 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    __sdf_local_9 = __sdf_local_311;
    return __sdf_local_9;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    void ((): bigint => {
    const __sdf_local_314 = ((): bigint => {
    const __sdf_local_312 = ((): bigint => {
    void undefined;
    return __sdf_local_9;
})();
    const __sdf_local_313 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_312), BigInt(__sdf_local_313), "+", 0n));
})();
    void undefined;
    __sdf_local_9 = __sdf_local_314;
    return __sdf_local_9;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    void ((): bigint => {
    const __sdf_local_317 = ((): bigint => {
    const __sdf_local_315 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    const __sdf_local_316 = ((): bigint => {
    void undefined;
    return __sdf_local_12;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_315), BigInt(__sdf_local_316), "+", 0n));
})();
    void undefined;
    __sdf_local_7 = __sdf_local_317;
    return __sdf_local_7;
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_318 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_11;
})()));
    const __sdf_local_319 = ((): number => {
    void undefined;
    return 10;
})();
    void undefined;
    return (__sdf_local_318 === __sdf_local_319);
})()) {
    void ((): bigint => {
    const __sdf_local_322 = ((): bigint => {
    const __sdf_local_320 = ((): bigint => {
    void undefined;
    return __sdf_local_8;
})();
    const __sdf_local_321 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_320), BigInt(__sdf_local_321), "+", 0n));
})();
    void undefined;
    __sdf_local_8 = __sdf_local_322;
    return __sdf_local_8;
})();
    void ((): bigint => {
    const __sdf_local_323 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    __sdf_local_9 = __sdf_local_323;
    return __sdf_local_9;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    void ((): bigint => {
    const __sdf_local_326 = ((): bigint => {
    const __sdf_local_324 = ((): bigint => {
    void undefined;
    return __sdf_local_9;
})();
    const __sdf_local_325 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_324), BigInt(__sdf_local_325), "+", 0n));
})();
    void undefined;
    __sdf_local_9 = __sdf_local_326;
    return __sdf_local_9;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    return ((): boolean => {
    void undefined;
    return true;
})();
} else {
    return ((): boolean => {
    void undefined;
    return false;
})();
}
})();
})()) {
    }
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_327 = ((): bigint => {
    void undefined;
    return __sdf_local_7;
})();
    const __sdf_local_328 = ((): bigint => {
    void undefined;
    return __sdf_p_5;
})();
    void undefined;
    return (__sdf_local_327 === __sdf_local_328);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): __sdf_public_type_92 => {
    const __sdf_local_329 = ((): bigint => {
    void undefined;
    return __sdf_p_5;
})();
    const __sdf_local_330 = ((): bigint => {
    void undefined;
    return __sdf_local_8;
})();
    const __sdf_local_331 = ((): bigint => {
    void undefined;
    return __sdf_local_9;
})();
    void undefined;
    return __sdf_nominal_wrap_92({__sdf_field_93: __sdf_local_329, __sdf_field_94: __sdf_local_330, __sdf_field_95: __sdf_local_331});
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    void ((): undefined => {
    const __sdf_match_2896 = ((): __SdfMaybe<__sdf_public_type_92> => {
    void undefined;
    return __sdf_local_10;
})();
switch ((__sdf_match_2896).sdf_tag) {
case 1: {
    const __sdf_local_15 = (__sdf_match_2896).sdf_payload;
    {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): __sdf_public_type_92 => {
    void undefined;
    return __sdf_local_15;
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
    }
}
case 0: {
    {
    }
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_92, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "utf8-boundary";
})()} as __SdfOutcome<__sdf_public_type_92, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    throw new Error("unreachable transfer");
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<__sdf_public_type_92, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_119(__sdf_p_16: string, __sdf_p_17: Uint8Array, __sdf_p_18: bigint, __sdf_p_19: bigint): __SdfOutcome<__sdf_public_type_99, string> {
    sdfValidateString(__sdf_p_16);
    __sdf_u64(__sdf_p_18);
    __sdf_u64(__sdf_p_19);
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_22 = ((): __sdf_public_type_99 => {
    const __sdf_match_2 = __sdf_public_fn_117(((): string => {
    void undefined;
    return __sdf_p_16;
})(), ((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
    void undefined;
    return __sdf_p_17;
})();
})(), ((): bigint => {
    void undefined;
    return ((): bigint => {
    void undefined;
    return __sdf_p_18;
})();
})(), ((): bigint => {
    void undefined;
    return ((): bigint => {
    void undefined;
    return __sdf_p_19;
})();
})());
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_20 = (__sdf_match_2).sdf_success;
    return ((): __sdf_public_type_99 => {
    void undefined;
    return __sdf_local_20;
})();
}
case 2: {
    const __sdf_local_21 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_99, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_21;
})()} as __SdfOutcome<__sdf_public_type_99, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_25 = ((): __sdf_public_type_92 => {
    const __sdf_match_55 = __sdf_public_fn_118(((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
    void undefined;
    return __sdf_p_17;
})();
})(), ((): bigint => {
    void undefined;
    return ((): bigint => {
    void undefined;
    return __sdf_p_18;
})();
})());
switch ((__sdf_match_55).sdf_tag) {
case 1: {
    const __sdf_local_23 = (__sdf_match_55).sdf_success;
    return ((): __sdf_public_type_92 => {
    void undefined;
    return __sdf_local_23;
})();
}
case 2: {
    const __sdf_local_24 = (__sdf_match_55).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_99, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_24;
})()} as __SdfOutcome<__sdf_public_type_99, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_28 = ((): __sdf_public_type_92 => {
    const __sdf_match_94 = __sdf_public_fn_118(((): Uint8Array => {
    void undefined;
    return __sdf_p_17;
})(), ((): bigint => {
    void undefined;
    return ((): bigint => {
    void undefined;
    return __sdf_p_19;
})();
})());
switch ((__sdf_match_94).sdf_tag) {
case 1: {
    const __sdf_local_26 = (__sdf_match_94).sdf_success;
    return ((): __sdf_public_type_92 => {
    void undefined;
    return __sdf_local_26;
})();
}
case 2: {
    const __sdf_local_27 = (__sdf_match_94).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_99, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_27;
})()} as __SdfOutcome<__sdf_public_type_99, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    return ((): __SdfOutcome<__sdf_public_type_99, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): __sdf_public_type_99 => {
    const __sdf_local_336 = ((): string => {
    const __sdf_local_332 = ((): __sdf_public_type_99 => {
    void undefined;
    return __sdf_local_22;
})();
    void undefined;
    return (__sdf_nominal_unwrap_99(__sdf_local_332)).__sdf_field_100;
})();
    const __sdf_local_337 = ((): bigint => {
    void undefined;
    return __sdf_p_18;
})();
    const __sdf_local_338 = ((): bigint => {
    void undefined;
    return __sdf_p_19;
})();
    const __sdf_local_339 = ((): __SdfMaybe<__sdf_public_type_96> => {
    void undefined;
    return ({sdf_tag: 1, sdf_payload: ((): __sdf_public_type_96 => {
    const __sdf_local_333 = ((): __sdf_public_type_92 => {
    void undefined;
    return __sdf_local_25;
})();
    const __sdf_local_334 = ((): __sdf_public_type_92 => {
    void undefined;
    return __sdf_local_28;
})();
    void undefined;
    return __sdf_nominal_wrap_96({__sdf_field_97: __sdf_local_333, __sdf_field_98: __sdf_local_334});
})()} as __SdfMaybe<__sdf_public_type_96>);
})();
    const __sdf_local_340 = ((): Uint8Array => {
    const __sdf_local_335 = ((): __sdf_public_type_99 => {
    void undefined;
    return __sdf_local_22;
})();
    void undefined;
    return __sdf_bytes_copy((__sdf_nominal_unwrap_99(__sdf_local_335)).__sdf_field_104);
})();
    void undefined;
    return __sdf_nominal_wrap_99({__sdf_field_100: __sdf_local_336, __sdf_field_101: __sdf_local_337, __sdf_field_102: __sdf_local_338, __sdf_field_103: __sdf_local_339, __sdf_field_104: __sdf_local_340});
})()} as __SdfOutcome<__sdf_public_type_99, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<__sdf_public_type_99, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_120(__sdf_p_29: __sdf_public_type_99): __sdf_public_type_99 {
    return ((): __sdf_public_type_99 => {
    const __sdf_local_346 = ((): string => {
    const __sdf_local_341 = ((): __sdf_public_type_99 => {
    void undefined;
    return __sdf_p_29;
})();
    void undefined;
    return (__sdf_nominal_unwrap_99(__sdf_local_341)).__sdf_field_100;
})();
    const __sdf_local_347 = ((): bigint => {
    const __sdf_local_342 = ((): __sdf_public_type_99 => {
    void undefined;
    return __sdf_p_29;
})();
    void undefined;
    return (__sdf_nominal_unwrap_99(__sdf_local_342)).__sdf_field_101;
})();
    const __sdf_local_348 = ((): bigint => {
    const __sdf_local_343 = ((): __sdf_public_type_99 => {
    void undefined;
    return __sdf_p_29;
})();
    void undefined;
    return (__sdf_nominal_unwrap_99(__sdf_local_343)).__sdf_field_102;
})();
    const __sdf_local_349 = ((): __SdfMaybe<__sdf_public_type_96> => {
    const __sdf_local_344 = ((): __sdf_public_type_99 => {
    void undefined;
    return __sdf_p_29;
})();
    void undefined;
    return __sdf_maybe_copy((__sdf_nominal_unwrap_99(__sdf_local_344)).__sdf_field_103, (__sdf_copy_0: __sdf_public_type_96): __sdf_public_type_96 => {
    return __sdf_copy_0;
});
})();
    const __sdf_local_350 = __sdf_bytes_copy(((): Uint8Array => {
    const __sdf_local_345 = ((): __sdf_public_type_99 => {
    void undefined;
    return __sdf_p_29;
})();
    void undefined;
    return __sdf_bytes_copy((__sdf_nominal_unwrap_99(__sdf_local_345)).__sdf_field_104);
})());
    void undefined;
    return __sdf_nominal_wrap_99({__sdf_field_100: __sdf_local_346, __sdf_field_101: __sdf_local_347, __sdf_field_102: __sdf_local_348, __sdf_field_103: __sdf_local_349, __sdf_field_104: __sdf_local_350});
})();
  }
function __sdf_public_fn_121(__sdf_p_30: __sdf_public_type_105): boolean {
    return ((): boolean => {
    void undefined;
    return ((): boolean => {
if (((): boolean => {
    const __sdf_local_351 = ((): string => {
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_p_30)).__sdf_field_106;
})();
    const __sdf_local_352 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_351 === __sdf_local_352);
})()) {
    return ((): boolean => {
    void undefined;
    return true;
})();
} else {
    return ((): boolean => {
    void undefined;
    return ((): boolean => {
if (((): boolean => {
    const __sdf_local_353 = ((): string => {
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_p_30)).__sdf_field_107;
})();
    const __sdf_local_354 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_353 === __sdf_local_354);
})()) {
    return ((): boolean => {
    void undefined;
    return true;
})();
} else {
    return ((): boolean => {
    void undefined;
    return ((): boolean => {
if (((): boolean => {
    const __sdf_local_355 = ((): string => {
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_p_30)).__sdf_field_108;
})();
    const __sdf_local_356 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_355 === __sdf_local_356);
})()) {
    return ((): boolean => {
    void undefined;
    return true;
})();
} else {
    return ((): boolean => {
    void undefined;
    return false;
})();
}
})();
})();
}
})();
})();
}
})();
})();
  }
function __sdf_public_fn_122(__sdf_p_31: __sdf_public_type_105, __sdf_p_32: __sdf_public_type_105): boolean {
    return ((): boolean => {
    void undefined;
    return ((): boolean => {
if (((): boolean => {
    const __sdf_local_357 = ((): string => {
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_p_31)).__sdf_field_106;
})();
    const __sdf_local_358 = ((): string => {
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_p_32)).__sdf_field_106;
})();
    void undefined;
    return (__sdf_local_357 === __sdf_local_358);
})()) {
    return ((): boolean => {
    void undefined;
    return ((): boolean => {
if (((): boolean => {
    const __sdf_local_359 = ((): string => {
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_p_31)).__sdf_field_107;
})();
    const __sdf_local_360 = ((): string => {
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_p_32)).__sdf_field_107;
})();
    void undefined;
    return (__sdf_local_359 === __sdf_local_360);
})()) {
    return ((): boolean => {
    void undefined;
    return ((): boolean => {
if (((): boolean => {
    const __sdf_local_361 = ((): string => {
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_p_31)).__sdf_field_108;
})();
    const __sdf_local_362 = ((): string => {
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_p_32)).__sdf_field_108;
})();
    void undefined;
    return (__sdf_local_361 === __sdf_local_362);
})()) {
    return ((): boolean => {
    void undefined;
    return true;
})();
} else {
    return ((): boolean => {
    void undefined;
    return false;
})();
}
})();
})();
} else {
    return ((): boolean => {
    void undefined;
    return false;
})();
}
})();
})();
} else {
    return ((): boolean => {
    void undefined;
    return false;
})();
}
})();
})();
  }
function __sdf_public_fn_123(__sdf_p_33: string, __sdf_p_34: string, __sdf_p_35: string): __SdfOutcome<__sdf_public_type_105, string> {
    sdfValidateString(__sdf_p_33);
    sdfValidateString(__sdf_p_34);
    sdfValidateString(__sdf_p_35);
    const __sdf_return_token = Symbol();
    try {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_363 = ((): string => {
    void undefined;
    return __sdf_p_33;
})();
    const __sdf_local_364 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_363 === __sdf_local_364);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_105, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<__sdf_public_type_105, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_365 = ((): string => {
    void undefined;
    return __sdf_p_34;
})();
    const __sdf_local_366 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_365 === __sdf_local_366);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_105, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<__sdf_public_type_105, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_367 = ((): string => {
    void undefined;
    return __sdf_p_35;
})();
    const __sdf_local_368 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_367 === __sdf_local_368);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_105, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<__sdf_public_type_105, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
}
})();
})();
    return ((): __SdfOutcome<__sdf_public_type_105, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): __sdf_public_type_105 => {
    const __sdf_local_369 = ((): string => {
    void undefined;
    return __sdf_p_33;
})();
    const __sdf_local_370 = ((): string => {
    void undefined;
    return __sdf_p_34;
})();
    const __sdf_local_371 = ((): string => {
    void undefined;
    return __sdf_p_35;
})();
    void undefined;
    return __sdf_nominal_wrap_105({__sdf_field_106: __sdf_local_369, __sdf_field_107: __sdf_local_370, __sdf_field_108: __sdf_local_371});
})()} as __SdfOutcome<__sdf_public_type_105, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<__sdf_public_type_105, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_124(__sdf_p_36: string, __sdf_p_37: __sdf_public_type_105): __SdfOutcome<__sdf_public_type_109, string> {
    sdfValidateString(__sdf_p_36);
    const __sdf_return_token = Symbol();
    try {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_372 = ((): string => {
    void undefined;
    return __sdf_p_36;
})();
    const __sdf_local_373 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_372 === __sdf_local_373);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_109, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<__sdf_public_type_109, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_375 = ((): string => {
    const __sdf_local_374 = ((): __sdf_public_type_105 => {
    void undefined;
    return __sdf_p_37;
})();
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_local_374)).__sdf_field_106;
})();
    const __sdf_local_376 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_375 === __sdf_local_376);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_109, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<__sdf_public_type_109, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_378 = ((): string => {
    const __sdf_local_377 = ((): __sdf_public_type_105 => {
    void undefined;
    return __sdf_p_37;
})();
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_local_377)).__sdf_field_107;
})();
    const __sdf_local_379 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_378 === __sdf_local_379);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_109, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<__sdf_public_type_109, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_381 = ((): string => {
    const __sdf_local_380 = ((): __sdf_public_type_105 => {
    void undefined;
    return __sdf_p_37;
})();
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_local_380)).__sdf_field_108;
})();
    const __sdf_local_382 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_381 === __sdf_local_382);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_109, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<__sdf_public_type_109, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
}
})();
})();
}
})();
})();
    return ((): __SdfOutcome<__sdf_public_type_109, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): __sdf_public_type_109 => {
    const __sdf_local_383 = ((): string => {
    void undefined;
    return __sdf_p_36;
})();
    const __sdf_local_384 = ((): __sdf_public_type_105 => {
    void undefined;
    return __sdf_p_37;
})();
    void undefined;
    return __sdf_nominal_wrap_109({__sdf_field_110: __sdf_local_383, __sdf_field_111: __sdf_local_384});
})()} as __SdfOutcome<__sdf_public_type_109, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<__sdf_public_type_109, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_125(__sdf_p_38: __sdf_public_type_105, __sdf_p_39: string, __sdf_p_40: ReadonlyArray<__sdf_public_type_99>, __sdf_p_41: ReadonlyArray<__sdf_public_type_109>): __SdfOutcome<__sdf_public_type_112, string> {
    sdfValidateString(__sdf_p_39);
    const __sdf_return_token = Symbol();
    try {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_386 = ((): string => {
    const __sdf_local_385 = ((): __sdf_public_type_105 => {
    void undefined;
    return __sdf_p_38;
})();
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_local_385)).__sdf_field_106;
})();
    const __sdf_local_387 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_386 === __sdf_local_387);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_112, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<__sdf_public_type_112, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_389 = ((): string => {
    const __sdf_local_388 = ((): __sdf_public_type_105 => {
    void undefined;
    return __sdf_p_38;
})();
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_local_388)).__sdf_field_107;
})();
    const __sdf_local_390 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_389 === __sdf_local_390);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_112, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<__sdf_public_type_112, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_392 = ((): string => {
    const __sdf_local_391 = ((): __sdf_public_type_105 => {
    void undefined;
    return __sdf_p_38;
})();
    void undefined;
    return (__sdf_nominal_unwrap_105(__sdf_local_391)).__sdf_field_108;
})();
    const __sdf_local_393 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_392 === __sdf_local_393);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_112, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<__sdf_public_type_112, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_394 = ((): string => {
    void undefined;
    return __sdf_p_39;
})();
    const __sdf_local_395 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_394 === __sdf_local_395);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_112, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<__sdf_public_type_112, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
}
})();
})();
}
})();
})();
    return ((): __SdfOutcome<__sdf_public_type_112, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): __sdf_public_type_112 => {
    const __sdf_local_396 = ((): __sdf_public_type_105 => {
    void undefined;
    return __sdf_p_38;
})();
    const __sdf_local_397 = ((): string => {
    void undefined;
    return __sdf_p_39;
})();
    const __sdf_local_398 = ((): ReadonlyArray<__sdf_public_type_99> => {
    void undefined;
    return __sdf_p_40;
})();
    const __sdf_local_399 = ((): ReadonlyArray<__sdf_public_type_109> => {
    void undefined;
    return __sdf_p_41;
})();
    void undefined;
    return __sdf_nominal_wrap_112({__sdf_field_113: __sdf_local_396, __sdf_field_114: __sdf_local_397, __sdf_field_115: __sdf_local_398, __sdf_field_116: __sdf_local_399});
})()} as __SdfOutcome<__sdf_public_type_112, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<__sdf_public_type_112, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_126(__sdf_p_42: ReadonlyArray<__sdf_public_type_112>, __sdf_p_43: __sdf_public_type_105, __sdf_p_44: bigint): __SdfMaybe<bigint> {
    __sdf_u64(__sdf_p_44);
    const __sdf_return_token = Symbol();
    try {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_400 = ((): bigint => {
    void undefined;
    return __sdf_p_44;
})();
    const __sdf_local_401 = ((): bigint => {
    void undefined;
    return __sdf_seq_len(__sdf_p_42);
})();
    void undefined;
    return (__sdf_local_400 > __sdf_local_401);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfMaybe<bigint> => {
    void undefined;
    return ({sdf_tag: 0} as __SdfMaybe<bigint>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    {
    let __sdf_local_45 = ((): bigint => {
    void undefined;
    return 0n;
})();
    while (((): boolean => {
    const __sdf_local_403 = ((): bigint => {
    void undefined;
    return __sdf_local_45;
})();
    const __sdf_local_404 = ((): bigint => {
    void undefined;
    return __sdf_p_44;
})();
    void undefined;
    return (__sdf_local_403 < __sdf_local_404);
})()) {
    const __sdf_local_46 = ((): __sdf_public_type_105 => {
    void undefined;
    return ((): __sdf_public_type_105 => {
    const __sdf_local_407 = ((): __sdf_public_type_112 => {
    const __sdf_local_405 = ((): ReadonlyArray<__sdf_public_type_112> => {
    void undefined;
    return __sdf_seq_copy(__sdf_p_42, (__sdf_copy_0: __sdf_public_type_112): __sdf_public_type_112 => {
    return __sdf_copy_0;
});
})();
    const __sdf_local_406 = ((): bigint => {
    void undefined;
    return __sdf_local_45;
})();
    void undefined;
    return __sdf_seq_read(__sdf_local_405, __sdf_local_406);
})();
    void undefined;
    return (__sdf_nominal_unwrap_112(__sdf_local_407)).__sdf_field_113;
})();
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    return __sdf_public_fn_122(__sdf_local_46, __sdf_p_43);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfMaybe<bigint> => {
    void undefined;
    return ({sdf_tag: 1, sdf_payload: ((): bigint => {
    void undefined;
    return __sdf_local_45;
})()} as __SdfMaybe<bigint>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    __sdf_local_45 = __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_45), BigInt(1n), "+", 0n));
    }
    }
    return ((): __SdfMaybe<bigint> => {
    void undefined;
    return ({sdf_tag: 0} as __SdfMaybe<bigint>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfMaybe<bigint>;
        throw transfer;
    }
  }
function __sdf_public_fn_127(__sdf_p_47: ReadonlyArray<string>, __sdf_p_48: string): boolean {
    sdfValidateString(__sdf_p_48);
    const __sdf_return_token = Symbol();
    try {
    for (const __sdf_each_49 of ((): ReadonlyArray<string> => {
    void undefined;
    return __sdf_seq_copy(__sdf_p_47, (__sdf_copy_0: string): string => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_49 = __sdf_each_49;
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_409 = ((): string => {
    void undefined;
    return __sdf_local_49;
})();
    const __sdf_local_410 = ((): string => {
    void undefined;
    return __sdf_p_48;
})();
    void undefined;
    return (__sdf_local_409 === __sdf_local_410);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): boolean => {
    void undefined;
    return true;
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    }
    return ((): boolean => {
    void undefined;
    return false;
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as boolean;
        throw transfer;
    }
  }
function __sdf_public_fn_128(__sdf_p_50: ReadonlyArray<__sdf_public_type_112>, __sdf_p_51: bigint, __sdf_p_52: bigint): __SdfOutcome<boolean, string> {
    __sdf_u64(__sdf_p_51);
    __sdf_u64(__sdf_p_52);
    const __sdf_return_token = Symbol();
    try {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_412 = ((): bigint => {
    const __sdf_local_411 = ((): ReadonlyArray<__sdf_public_type_112> => {
    void undefined;
    return __sdf_p_50;
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_411);
})();
    const __sdf_local_413 = ((): bigint => {
    void undefined;
    return __sdf_p_51;
})();
    void undefined;
    return (__sdf_local_412 > __sdf_local_413);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<boolean, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "entry-limit";
})()} as __SdfOutcome<boolean, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    let __sdf_local_53: bigint = ((): bigint => {
    void undefined;
    return 0n;
})();
    {
    let __sdf_local_54 = ((): bigint => {
    void undefined;
    return 0n;
})();
    while (((): boolean => {
    const __sdf_local_416 = ((): bigint => {
    void undefined;
    return __sdf_local_54;
})();
    const __sdf_local_417 = ((): bigint => {
    const __sdf_local_415 = ((): ReadonlyArray<__sdf_public_type_112> => {
    void undefined;
    return __sdf_p_50;
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_415);
})();
    void undefined;
    return (__sdf_local_416 < __sdf_local_417);
})()) {
    const __sdf_local_55 = ((): __sdf_public_type_112 => {
    void undefined;
    return ((): __sdf_public_type_112 => {
    const __sdf_local_418 = ((): ReadonlyArray<__sdf_public_type_112> => {
    void undefined;
    return __sdf_p_50;
})();
    const __sdf_local_419 = ((): bigint => {
    void undefined;
    return __sdf_local_54;
})();
    void undefined;
    return __sdf_seq_read(__sdf_local_418, __sdf_local_419);
})();
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    return __sdf_public_fn_121((__sdf_nominal_unwrap_112(__sdf_local_55)).__sdf_field_113);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<boolean, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<boolean, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_421 = ((): string => {
    const __sdf_local_420 = ((): __sdf_public_type_112 => {
    void undefined;
    return __sdf_local_55;
})();
    void undefined;
    return (__sdf_nominal_unwrap_112(__sdf_local_420)).__sdf_field_114;
})();
    const __sdf_local_422 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_421 === __sdf_local_422);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<boolean, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-identity";
})()} as __SdfOutcome<boolean, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
}
})();
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_match_189 = ((): __SdfMaybe<bigint> => {
    return __sdf_public_fn_126(__sdf_p_50, (__sdf_nominal_unwrap_112(__sdf_local_55)).__sdf_field_113, __sdf_local_54);
})();
switch ((__sdf_match_189).sdf_tag) {
case 1: {
    return true;
}
case 0: {
    return false;
}
}
throw new TypeError("invalid match tag");
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<boolean, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "duplicate-element";
})()} as __SdfOutcome<boolean, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_427 = ((): bigint => {
    const __sdf_local_424 = ((): ReadonlyArray<__sdf_public_type_109> => {
    const __sdf_local_423 = ((): __sdf_public_type_112 => {
    void undefined;
    return __sdf_local_55;
})();
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_112(__sdf_local_423)).__sdf_field_116, (__sdf_copy_0: __sdf_public_type_109): __sdf_public_type_109 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_424);
})();
    const __sdf_local_428 = ((): bigint => {
    const __sdf_local_425 = ((): bigint => {
    void undefined;
    return __sdf_p_52;
})();
    const __sdf_local_426 = ((): bigint => {
    void undefined;
    return __sdf_local_53;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_425), BigInt(__sdf_local_426), "-", 0n));
})();
    void undefined;
    return (__sdf_local_427 > __sdf_local_428);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<boolean, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "link-limit";
})()} as __SdfOutcome<boolean, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    void ((): bigint => {
    const __sdf_local_433 = ((): bigint => {
    const __sdf_local_431 = ((): bigint => {
    void undefined;
    return __sdf_local_53;
})();
    const __sdf_local_432 = ((): bigint => {
    const __sdf_local_430 = ((): ReadonlyArray<__sdf_public_type_109> => {
    const __sdf_local_429 = ((): __sdf_public_type_112 => {
    void undefined;
    return __sdf_local_55;
})();
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_112(__sdf_local_429)).__sdf_field_116, (__sdf_copy_0: __sdf_public_type_109): __sdf_public_type_109 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_430);
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_431), BigInt(__sdf_local_432), "+", 0n));
})();
    void undefined;
    __sdf_local_53 = __sdf_local_433;
    return __sdf_local_53;
})();
    for (const __sdf_each_56 of ((): ReadonlyArray<__sdf_public_type_109> => {
    const __sdf_local_434 = ((): __sdf_public_type_112 => {
    void undefined;
    return __sdf_local_55;
})();
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_112(__sdf_local_434)).__sdf_field_116, (__sdf_copy_0: __sdf_public_type_109): __sdf_public_type_109 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_56 = __sdf_each_56;
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_437 = ((): string => {
    const __sdf_local_436 = ((): __sdf_public_type_109 => {
    void undefined;
    return __sdf_local_56;
})();
    void undefined;
    return (__sdf_nominal_unwrap_109(__sdf_local_436)).__sdf_field_110;
})();
    const __sdf_local_438 = ((): string => {
    void undefined;
    return "";
})();
    void undefined;
    return (__sdf_local_437 === __sdf_local_438);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<boolean, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-role";
})()} as __SdfOutcome<boolean, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_match_396 = ((): __SdfMaybe<bigint> => {
    return __sdf_public_fn_126(__sdf_p_50, (__sdf_nominal_unwrap_109(__sdf_local_56)).__sdf_field_111, __sdf_local_54);
})();
switch ((__sdf_match_396).sdf_tag) {
case 1: {
    return true;
}
case 0: {
    return false;
}
}
throw new TypeError("invalid match tag");
})()) {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<boolean, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "parent-not-earlier";
})()} as __SdfOutcome<boolean, string>);
})());
}
})();
})();
    }
    __sdf_local_54 = __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_54), BigInt(1n), "+", 0n));
    }
    }
    return ((): __SdfOutcome<boolean, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): boolean => {
    void undefined;
    return true;
})()} as __SdfOutcome<boolean, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<boolean, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_129(__sdf_p_57: ReadonlyArray<__sdf_public_type_105>, __sdf_p_58: ReadonlyArray<__sdf_public_type_105>): ReadonlyArray<__sdf_public_type_105> {
    return ((): ReadonlyArray<__sdf_public_type_105> => {
    void undefined;
    return __sdf_seq_generate(((): bigint => {
    const __sdf_local_439 = ((): bigint => {
    void undefined;
    return __sdf_seq_len(__sdf_p_57);
})();
    const __sdf_local_440 = ((): bigint => {
    void undefined;
    return __sdf_seq_len(__sdf_p_58);
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_439), BigInt(__sdf_local_440), "+", 0n));
})(), (__sdf_local_59: bigint): __sdf_public_type_105 => {
    return ((): __sdf_public_type_105 => {
    void undefined;
    return ((): __sdf_public_type_105 => {
if (((): boolean => {
    const __sdf_local_441 = ((): bigint => {
    void undefined;
    return __sdf_local_59;
})();
    const __sdf_local_442 = ((): bigint => {
    void undefined;
    return __sdf_seq_len(__sdf_p_57);
})();
    void undefined;
    return (__sdf_local_441 < __sdf_local_442);
})()) {
    return ((): __sdf_public_type_105 => {
    void undefined;
    return ((): __sdf_public_type_105 => {
    const __sdf_local_443 = ((): ReadonlyArray<__sdf_public_type_105> => {
    void undefined;
    return __sdf_seq_copy(__sdf_p_57, (__sdf_copy_0: __sdf_public_type_105): __sdf_public_type_105 => {
    return __sdf_copy_0;
});
})();
    const __sdf_local_444 = ((): bigint => {
    void undefined;
    return __sdf_local_59;
})();
    void undefined;
    return __sdf_seq_read(__sdf_local_443, __sdf_local_444);
})();
})();
} else {
    return ((): __sdf_public_type_105 => {
    void undefined;
    return ((): __sdf_public_type_105 => {
    const __sdf_local_447 = ((): ReadonlyArray<__sdf_public_type_105> => {
    void undefined;
    return __sdf_seq_copy(__sdf_p_58, (__sdf_copy_0: __sdf_public_type_105): __sdf_public_type_105 => {
    return __sdf_copy_0;
});
})();
    const __sdf_local_448 = ((): bigint => {
    const __sdf_local_445 = ((): bigint => {
    void undefined;
    return __sdf_local_59;
})();
    const __sdf_local_446 = ((): bigint => {
    void undefined;
    return __sdf_seq_len(__sdf_p_57);
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_445), BigInt(__sdf_local_446), "-", 0n));
})();
    void undefined;
    return __sdf_seq_read(__sdf_local_447, __sdf_local_448);
})();
})();
}
})();
})();
});
})();
  }
function __sdf_public_fn_130(__sdf_p_60: ReadonlyArray<__sdf_public_type_99>, __sdf_p_61: ReadonlyArray<__sdf_public_type_99>): ReadonlyArray<__sdf_public_type_99> {
    return ((): ReadonlyArray<__sdf_public_type_99> => {
    void undefined;
    return __sdf_seq_generate(((): bigint => {
    const __sdf_local_449 = ((): bigint => {
    void undefined;
    return __sdf_seq_len(__sdf_p_60);
})();
    const __sdf_local_450 = ((): bigint => {
    void undefined;
    return __sdf_seq_len(__sdf_p_61);
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_449), BigInt(__sdf_local_450), "+", 0n));
})(), (__sdf_local_62: bigint): __sdf_public_type_99 => {
    return ((): __sdf_public_type_99 => {
    void undefined;
    return ((): __sdf_public_type_99 => {
if (((): boolean => {
    const __sdf_local_451 = ((): bigint => {
    void undefined;
    return __sdf_local_62;
})();
    const __sdf_local_452 = ((): bigint => {
    void undefined;
    return __sdf_seq_len(__sdf_p_60);
})();
    void undefined;
    return (__sdf_local_451 < __sdf_local_452);
})()) {
    return ((): __sdf_public_type_99 => {
    void undefined;
    return ((): __sdf_public_type_99 => {
    const __sdf_local_453 = ((): ReadonlyArray<__sdf_public_type_99> => {
    void undefined;
    return __sdf_seq_copy(__sdf_p_60, (__sdf_copy_0: __sdf_public_type_99): __sdf_public_type_99 => {
    return __sdf_copy_0;
});
})();
    const __sdf_local_454 = ((): bigint => {
    void undefined;
    return __sdf_local_62;
})();
    void undefined;
    return __sdf_seq_read(__sdf_local_453, __sdf_local_454);
})();
})();
} else {
    return ((): __sdf_public_type_99 => {
    void undefined;
    return ((): __sdf_public_type_99 => {
    const __sdf_local_457 = ((): ReadonlyArray<__sdf_public_type_99> => {
    void undefined;
    return __sdf_seq_copy(__sdf_p_61, (__sdf_copy_0: __sdf_public_type_99): __sdf_public_type_99 => {
    return __sdf_copy_0;
});
})();
    const __sdf_local_458 = ((): bigint => {
    const __sdf_local_455 = ((): bigint => {
    void undefined;
    return __sdf_local_62;
})();
    const __sdf_local_456 = ((): bigint => {
    void undefined;
    return __sdf_seq_len(__sdf_p_60);
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_455), BigInt(__sdf_local_456), "-", 0n));
})();
    void undefined;
    return __sdf_seq_read(__sdf_local_457, __sdf_local_458);
})();
})();
}
})();
})();
});
})();
  }
function __sdf_public_fn_131(__sdf_p_63: ReadonlyArray<__sdf_public_type_112>, __sdf_p_64: __sdf_public_type_105, __sdf_p_65: ReadonlyArray<string>, __sdf_p_66: bigint, __sdf_p_67: bigint): __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string> {
    __sdf_u64(__sdf_p_66);
    __sdf_u64(__sdf_p_67);
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_68 = ((): bigint => {
    const __sdf_local_459 = ((): ReadonlyArray<__sdf_public_type_112> => {
    void undefined;
    return __sdf_p_63;
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_459);
})();
    const __sdf_local_69 = ((): bigint => {
    void undefined;
    return 18446744073709551615n;
})();
    void ((): undefined => {
    const __sdf_match_21 = __sdf_public_fn_128(((): ReadonlyArray<__sdf_public_type_112> => {
    void undefined;
    return ((): ReadonlyArray<__sdf_public_type_112> => {
    void undefined;
    return __sdf_p_63;
})();
})(), ((): bigint => {
    void undefined;
    return ((): bigint => {
    void undefined;
    return __sdf_local_68;
})();
})(), ((): bigint => {
    void undefined;
    return __sdf_local_69;
})());
switch ((__sdf_match_21).sdf_tag) {
case 2: {
    const __sdf_local_70 = (__sdf_match_21).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_70;
})()} as __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string>);
})());
}
case 1: {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
}
throw new TypeError("invalid match tag");
})();
    let __sdf_local_71: ReadonlyArray<__sdf_public_type_105> = ((): ReadonlyArray<__sdf_public_type_105> => {
    const __sdf_local_460 = ((): __sdf_public_type_105 => {
    void undefined;
    return ((): __sdf_public_type_105 => {
    void undefined;
    return __sdf_p_64;
})();
})();
    void undefined;
    return ([__sdf_local_460] as ReadonlyArray<__sdf_public_type_105>);
})();
    let __sdf_local_72: ReadonlyArray<__sdf_public_type_99> = ((): ReadonlyArray<__sdf_public_type_99> => {
    void undefined;
    return ([] as ReadonlyArray<__sdf_public_type_99>);
})();
    let __sdf_local_73: bigint = ((): bigint => {
    void undefined;
    return 0n;
})();
    while (((): boolean => {
    void undefined;
    return ((): boolean => {
if (((): boolean => {
    const __sdf_local_463 = ((): bigint => {
    const __sdf_local_462 = ((): ReadonlyArray<__sdf_public_type_105> => {
    void undefined;
    return __sdf_local_71;
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_462);
})();
    const __sdf_local_464 = __sdf_u64(BigInt(((): number => {
    void undefined;
    return 0;
})()));
    void undefined;
    return (__sdf_local_463 > __sdf_local_464);
})()) {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_465 = ((): bigint => {
    void undefined;
    return __sdf_local_73;
})();
    const __sdf_local_466 = ((): bigint => {
    void undefined;
    return __sdf_p_66;
})();
    void undefined;
    return (__sdf_local_465 >= __sdf_local_466);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "trace-limit";
})()} as __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    void ((): bigint => {
    const __sdf_local_469 = ((): bigint => {
    const __sdf_local_467 = ((): bigint => {
    void undefined;
    return __sdf_local_73;
})();
    const __sdf_local_468 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_467), BigInt(__sdf_local_468), "+", 0n));
})();
    void undefined;
    __sdf_local_73 = __sdf_local_469;
    return __sdf_local_73;
})();
    const __sdf_local_74 = ((): __sdf_public_type_105 => {
    void undefined;
    return ((): __sdf_public_type_105 => {
    const __sdf_local_470 = ((): ReadonlyArray<__sdf_public_type_105> => {
    void undefined;
    return __sdf_local_71;
})();
    const __sdf_local_471 = ((): bigint => {
    void undefined;
    return 0n;
})();
    void undefined;
    return __sdf_seq_read(__sdf_local_470, __sdf_local_471);
})();
})();
    const __sdf_local_75 = ((): __SdfMaybe<bigint> => {
    return __sdf_public_fn_126(__sdf_p_63, __sdf_local_74, __sdf_local_68);
})();
    void ((): undefined => {
    const __sdf_match_225 = ((): __SdfMaybe<bigint> => {
    void undefined;
    return __sdf_local_75;
})();
switch ((__sdf_match_225).sdf_tag) {
case 1: {
    const __sdf_local_76 = (__sdf_match_225).sdf_payload;
    {
    }
    const __sdf_local_77 = ((): __sdf_public_type_112 => {
    void undefined;
    return ((): __sdf_public_type_112 => {
    const __sdf_local_472 = ((): ReadonlyArray<__sdf_public_type_112> => {
    void undefined;
    return __sdf_p_63;
})();
    const __sdf_local_473 = ((): bigint => {
    void undefined;
    return __sdf_local_76;
})();
    void undefined;
    return __sdf_seq_read(__sdf_local_472, __sdf_local_473);
})();
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_479 = ((): bigint => {
    const __sdf_local_475 = ((): ReadonlyArray<__sdf_public_type_99> => {
    const __sdf_local_474 = ((): __sdf_public_type_112 => {
    void undefined;
    return __sdf_local_77;
})();
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_112(__sdf_local_474)).__sdf_field_115, (__sdf_copy_0: __sdf_public_type_99): __sdf_public_type_99 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_475);
})();
    const __sdf_local_480 = ((): bigint => {
    const __sdf_local_477 = ((): bigint => {
    void undefined;
    return __sdf_p_67;
})();
    const __sdf_local_478 = ((): bigint => {
    const __sdf_local_476 = ((): ReadonlyArray<__sdf_public_type_99> => {
    void undefined;
    return __sdf_local_72;
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_476);
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_477), BigInt(__sdf_local_478), "-", 0n));
})();
    void undefined;
    return (__sdf_local_479 > __sdf_local_480);
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "origin-limit";
})()} as __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    void ((): ReadonlyArray<__sdf_public_type_99> => {
    const __sdf_local_481 = ((): ReadonlyArray<__sdf_public_type_99> => {
    return __sdf_public_fn_130(__sdf_local_72, (__sdf_nominal_unwrap_112(__sdf_local_77)).__sdf_field_115);
})();
    void undefined;
    __sdf_local_72 = __sdf_local_481;
    return __sdf_local_72;
})();
    let __sdf_local_78: ReadonlyArray<__sdf_public_type_105> = ((): ReadonlyArray<__sdf_public_type_105> => {
    void undefined;
    return ([] as ReadonlyArray<__sdf_public_type_105>);
})();
    for (const __sdf_each_79 of ((): ReadonlyArray<__sdf_public_type_109> => {
    const __sdf_local_482 = ((): __sdf_public_type_112 => {
    void undefined;
    return __sdf_local_77;
})();
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_112(__sdf_local_482)).__sdf_field_116, (__sdf_copy_0: __sdf_public_type_109): __sdf_public_type_109 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_79 = __sdf_each_79;
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    return __sdf_public_fn_127(__sdf_p_65, (__sdf_nominal_unwrap_109(__sdf_local_79)).__sdf_field_110);
})()) {
    void ((): ReadonlyArray<__sdf_public_type_105> => {
    const __sdf_local_486 = ((): ReadonlyArray<__sdf_public_type_105> => {
    const __sdf_arg_378_1 = ((): ReadonlyArray<__sdf_public_type_105> => {
    const __sdf_local_485 = ((): __sdf_public_type_105 => {
    const __sdf_local_484 = ((): __sdf_public_type_109 => {
    void undefined;
    return __sdf_local_79;
})();
    void undefined;
    return (__sdf_nominal_unwrap_109(__sdf_local_484)).__sdf_field_111;
})();
    void undefined;
    return ([__sdf_local_485] as ReadonlyArray<__sdf_public_type_105>);
})();
    return __sdf_public_fn_129(__sdf_local_78, __sdf_arg_378_1);
})();
    void undefined;
    __sdf_local_78 = __sdf_local_486;
    return __sdf_local_78;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    }
    const __sdf_local_81 = ((): ReadonlyArray<__sdf_public_type_105> => {
    void undefined;
    return __sdf_seq_generate(((): bigint => {
    const __sdf_local_488 = ((): bigint => {
    const __sdf_local_487 = ((): ReadonlyArray<__sdf_public_type_105> => {
    void undefined;
    return __sdf_local_71;
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_487);
})();
    const __sdf_local_489 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_488), BigInt(__sdf_local_489), "-", 0n));
})(), (__sdf_local_80: bigint): __sdf_public_type_105 => {
    return ((): __sdf_public_type_105 => {
    const __sdf_local_492 = ((): ReadonlyArray<__sdf_public_type_105> => {
    void undefined;
    return __sdf_local_71;
})();
    const __sdf_local_493 = ((): bigint => {
    const __sdf_local_490 = ((): bigint => {
    void undefined;
    return __sdf_local_80;
})();
    const __sdf_local_491 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_490), BigInt(__sdf_local_491), "+", 0n));
})();
    void undefined;
    return __sdf_seq_read(__sdf_local_492, __sdf_local_493);
})();
});
})();
    void ((): ReadonlyArray<__sdf_public_type_105> => {
    const __sdf_local_494 = ((): ReadonlyArray<__sdf_public_type_105> => {
    return __sdf_public_fn_129(__sdf_local_78, __sdf_local_81);
})();
    void undefined;
    __sdf_local_71 = __sdf_local_494;
    return __sdf_local_71;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
case 0: {
    {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "unknown-element";
})()} as __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string>);
})());
    }
}
}
throw new TypeError("invalid match tag");
})();
    return ((): boolean => {
    void undefined;
    return true;
})();
} else {
    return ((): boolean => {
    void undefined;
    return false;
})();
}
})();
})()) {
    }
    return ((): __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): ReadonlyArray<__sdf_public_type_99> => {
    void undefined;
    return __sdf_local_72;
})()} as __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_132(__sdf_p_82: ReadonlyArray<__sdf_public_type_112>, __sdf_p_83: __sdf_public_type_105, __sdf_p_84: bigint, __sdf_p_85: bigint): __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string> {
    __sdf_u64(__sdf_p_84);
    __sdf_u64(__sdf_p_85);
    const __sdf_local_86 = ((): ReadonlyArray<string> => {
    const __sdf_local_495 = ((): string => {
    void undefined;
    return "emitted_from";
})();
    const __sdf_local_496 = ((): string => {
    void undefined;
    return "derived_from";
})();
    void undefined;
    return ([__sdf_local_495, __sdf_local_496] as ReadonlyArray<string>);
})();
    return __sdf_public_fn_131(((): ReadonlyArray<__sdf_public_type_112> => {
    void undefined;
    return __sdf_p_82;
})(), ((): __sdf_public_type_105 => {
    void undefined;
    return __sdf_p_83;
})(), ((): ReadonlyArray<string> => {
    void undefined;
    return __sdf_local_86;
})(), ((): bigint => {
    void undefined;
    return __sdf_p_84;
})(), ((): bigint => {
    void undefined;
    return __sdf_p_85;
})());
  }
function __sdf_public_fn_133(__sdf_p_87: ReadonlyArray<__sdf_public_type_112>, __sdf_p_88: __sdf_public_type_105, __sdf_p_89: bigint, __sdf_p_90: bigint): __SdfOutcome<ReadonlyArray<__sdf_public_type_99>, string> {
    __sdf_u64(__sdf_p_89);
    __sdf_u64(__sdf_p_90);
    const __sdf_local_91 = ((): ReadonlyArray<string> => {
    const __sdf_local_497 = ((): string => {
    void undefined;
    return "emitted_from";
})();
    const __sdf_local_498 = ((): string => {
    void undefined;
    return "constructed_at";
})();
    const __sdf_local_499 = ((): string => {
    void undefined;
    return "transformed_by";
})();
    void undefined;
    return ([__sdf_local_497, __sdf_local_498, __sdf_local_499] as ReadonlyArray<string>);
})();
    return __sdf_public_fn_131(((): ReadonlyArray<__sdf_public_type_112> => {
    void undefined;
    return __sdf_p_87;
})(), ((): __sdf_public_type_105 => {
    void undefined;
    return __sdf_p_88;
})(), ((): ReadonlyArray<string> => {
    void undefined;
    return __sdf_local_91;
})(), ((): bigint => {
    void undefined;
    return __sdf_p_89;
})(), ((): bigint => {
    void undefined;
    return __sdf_p_90;
})());
  }

function __sdf_public_object(value: unknown): void {
  if (typeof value !== "object" || value === null) throw new __sdf_public_runtime.SdfTrap();
}
function __sdf_public_buffer(value: Uint8Array): Uint8Array {
  if (!(value instanceof Uint8Array)) throw new __sdf_public_runtime.SdfTrap();
  return value;
}
function __sdf_project_output<A,B>(slot: {value: A}, read: (value: A) => B, write: (value: B) => A): {value: B} {
  __sdf_public_object(slot);
  return { get value() { return read(slot.value); }, set value(value) { slot.value = write(value); } };
}
function __sdf_public_check<T>(value: T, validate: (value: T) => unknown): T {
  try { validate(value); } catch { throw new __sdf_public_runtime.SdfTrap(); }
  return value;
}
function __sdf_public_boolean(value: boolean): boolean {
  if (typeof value !== "boolean") throw new __sdf_public_runtime.SdfTrap();
  return value;
}
function __sdf_public_unit(value: undefined): undefined {
  if (value !== undefined) throw new __sdf_public_runtime.SdfTrap();
  return value;
}
function __sdf_public_bytes(value: Uint8Array): Uint8Array {
  if (!(value instanceof Uint8Array)) throw new __sdf_public_runtime.SdfTrap();
  return new Uint8Array(value);
}
function __sdf_public_sequence<A,B>(value: ReadonlyArray<A>, convert: (item: A) => B): ReadonlyArray<B> {
  if (!Array.isArray(value)) throw new __sdf_public_runtime.SdfTrap();
  return Array.from(value, convert);
}
function __sdf_public_in_maybe<A,B>(value: __sdf_public_runtime.SdfPresence<A>, convert: (item: A) => B): __SdfMaybe<B> {
  __sdf_public_object(value);
  switch (value.kind) {
    case "none": return {sdf_tag: 0};
    case "some": return {sdf_tag: 1, sdf_payload: convert(value.value)};
    default: throw new __sdf_public_runtime.SdfTrap();
  }
}
function __sdf_public_out_maybe<A,B>(value: __SdfMaybe<A>, convert: (item: A) => B): __sdf_public_runtime.SdfPresence<B> {
  return value.sdf_tag === 0 ? {kind: "none"} : {kind: "some", value: convert(value.sdf_payload)};
}
function __sdf_public_in_result<A,E,B,F>(value: __sdf_public_runtime.SdfResult<A,E>,
    success: (item: A) => B, failure: (item: E) => F): __SdfOutcome<B,F> {
  __sdf_public_object(value);
  switch (value.kind) {
    case "ok": return {sdf_tag: 1, sdf_success: success(value.value)};
    case "err": return {sdf_tag: 2, sdf_failure: failure(value.error)};
    default: throw new __sdf_public_runtime.SdfTrap();
  }
}
function __sdf_public_out_result<A,E,B,F>(value: __SdfOutcome<A,E>, success: (item: A) => B,
    failure: (item: E) => F): __sdf_public_runtime.SdfResult<B,F> {
  return value.sdf_tag === 1
    ? {kind: "ok", value: success(value.sdf_success)} : {kind: "err", error: failure(value.sdf_failure)};
}
export interface Position {
readonly offset: bigint;
readonly line: bigint;
readonly column: bigint;
}
function __sdf_public_in_92(value: Position): __sdf_public_type_92 {
__sdf_public_object(value);
return __sdf_nominal_wrap_92({
__sdf_field_93: __sdf_public_check(value.offset, __sdf_u64),
__sdf_field_94: __sdf_public_check(value.line, __sdf_u64),
__sdf_field_95: __sdf_public_check(value.column, __sdf_u64),
});
}
function __sdf_public_out_92(value: __sdf_public_type_92): Position {
const payload = __sdf_nominal_unwrap_92(value);
return {
offset: payload.__sdf_field_93,
line: payload.__sdf_field_94,
column: payload.__sdf_field_95,
};
}
export interface TextRange {
readonly start: Position;
readonly end: Position;
}
function __sdf_public_in_96(value: TextRange): __sdf_public_type_96 {
__sdf_public_object(value);
return __sdf_nominal_wrap_96({
__sdf_field_97: __sdf_public_in_92(value.start),
__sdf_field_98: __sdf_public_in_92(value.end),
});
}
function __sdf_public_out_96(value: __sdf_public_type_96): TextRange {
const payload = __sdf_nominal_unwrap_96(value);
return {
start: __sdf_public_out_92(payload.__sdf_field_97),
end: __sdf_public_out_92(payload.__sdf_field_98),
};
}
export interface Location {
readonly source: string;
readonly start: bigint;
readonly end: bigint;
readonly text: __sdf_public_runtime.SdfPresence<TextRange>;
readonly bytes: Uint8Array;
}
function __sdf_public_in_99(value: Location): __sdf_public_type_99 {
__sdf_public_object(value);
return __sdf_nominal_wrap_99({
__sdf_field_100: __sdf_public_check(value.source, sdfValidateString),
__sdf_field_101: __sdf_public_check(value.start, __sdf_u64),
__sdf_field_102: __sdf_public_check(value.end, __sdf_u64),
__sdf_field_103: __sdf_public_in_maybe(value.text, (value) => __sdf_public_in_96(value)),
__sdf_field_104: __sdf_public_bytes(value.bytes),
});
}
function __sdf_public_out_99(value: __sdf_public_type_99): Location {
const payload = __sdf_nominal_unwrap_99(value);
return {
source: payload.__sdf_field_100,
start: payload.__sdf_field_101,
end: payload.__sdf_field_102,
text: __sdf_public_out_maybe(payload.__sdf_field_103, (value) => __sdf_public_out_96(value)),
bytes: __sdf_public_bytes(payload.__sdf_field_104),
};
}
export interface ElementRef {
readonly artifact: string;
readonly revision: string;
readonly element: string;
}
function __sdf_public_in_105(value: ElementRef): __sdf_public_type_105 {
__sdf_public_object(value);
return __sdf_nominal_wrap_105({
__sdf_field_106: __sdf_public_check(value.artifact, sdfValidateString),
__sdf_field_107: __sdf_public_check(value.revision, sdfValidateString),
__sdf_field_108: __sdf_public_check(value.element, sdfValidateString),
});
}
function __sdf_public_out_105(value: __sdf_public_type_105): ElementRef {
const payload = __sdf_nominal_unwrap_105(value);
return {
artifact: payload.__sdf_field_106,
revision: payload.__sdf_field_107,
element: payload.__sdf_field_108,
};
}
export interface Relation {
readonly role: string;
readonly parent: ElementRef;
}
function __sdf_public_in_109(value: Relation): __sdf_public_type_109 {
__sdf_public_object(value);
return __sdf_nominal_wrap_109({
__sdf_field_110: __sdf_public_check(value.role, sdfValidateString),
__sdf_field_111: __sdf_public_in_105(value.parent),
});
}
function __sdf_public_out_109(value: __sdf_public_type_109): Relation {
const payload = __sdf_nominal_unwrap_109(value);
return {
role: payload.__sdf_field_110,
parent: __sdf_public_out_105(payload.__sdf_field_111),
};
}
export interface Entry {
readonly element: ElementRef;
readonly kind: string;
readonly locations: ReadonlyArray<Location>;
readonly relations: ReadonlyArray<Relation>;
}
function __sdf_public_in_112(value: Entry): __sdf_public_type_112 {
__sdf_public_object(value);
return __sdf_nominal_wrap_112({
__sdf_field_113: __sdf_public_in_105(value.element),
__sdf_field_114: __sdf_public_check(value.kind, sdfValidateString),
__sdf_field_115: __sdf_public_sequence(value.locations, (value) => __sdf_public_in_99(value)),
__sdf_field_116: __sdf_public_sequence(value.relations, (value) => __sdf_public_in_109(value)),
});
}
function __sdf_public_out_112(value: __sdf_public_type_112): Entry {
const payload = __sdf_nominal_unwrap_112(value);
return {
element: __sdf_public_out_105(payload.__sdf_field_113),
kind: payload.__sdf_field_114,
locations: __sdf_public_sequence(payload.__sdf_field_115, (value) => __sdf_public_out_99(value)),
relations: __sdf_public_sequence(payload.__sdf_field_116, (value) => __sdf_public_out_109(value)),
};
}
export function binaryLocation(arg_0: string, arg_1: Uint8Array, arg_2: bigint, arg_3: bigint): __sdf_public_runtime.SdfResult<Location, string> { return __sdf_public_out_result(__sdf_public_fn_117(__sdf_public_check(arg_0, sdfValidateString), __sdf_public_bytes(arg_1), __sdf_public_check(arg_2, __sdf_u64), __sdf_public_check(arg_3, __sdf_u64)), (value) => __sdf_public_out_99(value), (value) => value); }
export function textPosition(arg_4: Uint8Array, arg_5: bigint): __sdf_public_runtime.SdfResult<Position, string> { return __sdf_public_out_result(__sdf_public_fn_118(__sdf_public_bytes(arg_4), __sdf_public_check(arg_5, __sdf_u64)), (value) => __sdf_public_out_92(value), (value) => value); }
export function textLocation(arg_16: string, arg_17: Uint8Array, arg_18: bigint, arg_19: bigint): __sdf_public_runtime.SdfResult<Location, string> { return __sdf_public_out_result(__sdf_public_fn_119(__sdf_public_check(arg_16, sdfValidateString), __sdf_public_bytes(arg_17), __sdf_public_check(arg_18, __sdf_u64), __sdf_public_check(arg_19, __sdf_u64)), (value) => __sdf_public_out_99(value), (value) => value); }
export function detachLocation(arg_29: Location): Location { return __sdf_public_out_99(__sdf_public_fn_120(__sdf_public_in_99(arg_29))); }
export function makeElementRef(arg_33: string, arg_34: string, arg_35: string): __sdf_public_runtime.SdfResult<ElementRef, string> { return __sdf_public_out_result(__sdf_public_fn_123(__sdf_public_check(arg_33, sdfValidateString), __sdf_public_check(arg_34, sdfValidateString), __sdf_public_check(arg_35, sdfValidateString)), (value) => __sdf_public_out_105(value), (value) => value); }
export function makeRelation(arg_36: string, arg_37: ElementRef): __sdf_public_runtime.SdfResult<Relation, string> { return __sdf_public_out_result(__sdf_public_fn_124(__sdf_public_check(arg_36, sdfValidateString), __sdf_public_in_105(arg_37)), (value) => __sdf_public_out_109(value), (value) => value); }
export function makeEntry(arg_38: ElementRef, arg_39: string, arg_40: ReadonlyArray<Location>, arg_41: ReadonlyArray<Relation>): __sdf_public_runtime.SdfResult<Entry, string> { return __sdf_public_out_result(__sdf_public_fn_125(__sdf_public_in_105(arg_38), __sdf_public_check(arg_39, sdfValidateString), __sdf_public_sequence(arg_40, (value) => __sdf_public_in_99(value)), __sdf_public_sequence(arg_41, (value) => __sdf_public_in_109(value))), (value) => __sdf_public_out_112(value), (value) => value); }
export function validate(arg_50: ReadonlyArray<Entry>, arg_51: bigint, arg_52: bigint): __sdf_public_runtime.SdfResult<boolean, string> { return __sdf_public_out_result(__sdf_public_fn_128(__sdf_public_sequence(arg_50, (value) => __sdf_public_in_112(value)), __sdf_public_check(arg_51, __sdf_u64), __sdf_public_check(arg_52, __sdf_u64)), (value) => value, (value) => value); }
export function traceOrigins(arg_63: ReadonlyArray<Entry>, arg_64: ElementRef, arg_65: ReadonlyArray<string>, arg_66: bigint, arg_67: bigint): __sdf_public_runtime.SdfResult<ReadonlyArray<Location>, string> { return __sdf_public_out_result(__sdf_public_fn_131(__sdf_public_sequence(arg_63, (value) => __sdf_public_in_112(value)), __sdf_public_in_105(arg_64), __sdf_public_sequence(arg_65, (value) => __sdf_public_check(value, sdfValidateString)), __sdf_public_check(arg_66, __sdf_u64), __sdf_public_check(arg_67, __sdf_u64)), (value) => __sdf_public_sequence(value, (value) => __sdf_public_out_99(value)), (value) => value); }
export function traceAuthored(arg_82: ReadonlyArray<Entry>, arg_83: ElementRef, arg_84: bigint, arg_85: bigint): __sdf_public_runtime.SdfResult<ReadonlyArray<Location>, string> { return __sdf_public_out_result(__sdf_public_fn_132(__sdf_public_sequence(arg_82, (value) => __sdf_public_in_112(value)), __sdf_public_in_105(arg_83), __sdf_public_check(arg_84, __sdf_u64), __sdf_public_check(arg_85, __sdf_u64)), (value) => __sdf_public_sequence(value, (value) => __sdf_public_out_99(value)), (value) => value); }
export function traceConstruction(arg_87: ReadonlyArray<Entry>, arg_88: ElementRef, arg_89: bigint, arg_90: bigint): __sdf_public_runtime.SdfResult<ReadonlyArray<Location>, string> { return __sdf_public_out_result(__sdf_public_fn_133(__sdf_public_sequence(arg_87, (value) => __sdf_public_in_112(value)), __sdf_public_in_105(arg_88), __sdf_public_check(arg_89, __sdf_u64), __sdf_public_check(arg_90, __sdf_u64)), (value) => __sdf_public_sequence(value, (value) => __sdf_public_out_99(value)), (value) => value); }
