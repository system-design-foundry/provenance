package provenance
import "fmt"
import "math"
import "os"
import "unicode/utf8"
var _ = utf8.ValidString
func __sdf_write_line(value string) { fmt.Println(value) }
func __sdf_write_error(value string) { fmt.Fprintln(os.Stderr, value) }
type __sdf_maybe[T any] struct {
    sdf_tag uint8
    sdf_payload T
}
type __sdf_outcome[T, E any] struct {
    sdf_tag uint8
    sdf_success T
    sdf_failure E
}
type __sdf_public_type_92 struct {
__sdf_field_93 uint64
__sdf_field_94 uint64
__sdf_field_95 uint64
}
type __sdf_public_type_96 struct {
__sdf_field_97 __sdf_public_type_92
__sdf_field_98 __sdf_public_type_92
}
type __sdf_public_type_99 struct {
__sdf_field_100 string
__sdf_field_101 uint64
__sdf_field_102 uint64
__sdf_field_103 __sdf_maybe[__sdf_public_type_96]
__sdf_field_104 []byte
}
type __sdf_public_type_105 struct {
__sdf_field_106 string
__sdf_field_107 string
__sdf_field_108 string
}
type __sdf_public_type_109 struct {
__sdf_field_110 string
__sdf_field_111 __sdf_public_type_105
}
type __sdf_public_type_112 struct {
__sdf_field_113 __sdf_public_type_105
__sdf_field_114 string
__sdf_field_115 []__sdf_public_type_99
__sdf_field_116 []__sdf_public_type_109
}
type __sdf_integer interface { ~int8 | ~uint8 | ~int16 | ~uint16 | ~int32 | ~uint32 | ~int64 | ~uint64 }
func __sdf_bit_operand[T __sdf_integer](value T) T { return value }
func __sdf_shift_count(count, width uint32) uint32 {
    if count >= width { panic("integer shift out of range") }
    return count
}
func __sdf_logical_shift[S ~int8 | ~int16 | ~int32 | ~int64, U ~uint8 | ~uint16 | ~uint32 | ~uint64](value S, count uint32) S {
    return S(U(value) >> count)
}
func __sdf_integer_convert[To __sdf_integer, From __sdf_integer](value From) To {
    result := To(value)
    if (value < 0) != (result < 0) || From(result) != value { panic("integer conversion out of range") }
    return result
}
func __sdf_integer_op[T __sdf_integer](left, right T, operation byte) T {
    switch operation {
    case '+':
        result := left + right
        if (right > 0 && result < left) || (right < 0 && result > left) { panic("integer overflow") }
        return result
    case '-':
        result := left - right
        if (right > 0 && result > left) || (right < 0 && result < left) { panic("integer overflow") }
        return result
    case '*':
        result := left * right
        if (right != 0 && result / right != left) || (left < 0 && right < 0 && result < 0) {
            panic("integer overflow")
        }
        return result
    default:
        if right == 0 { panic("integer division by zero") }
        if left < 0 && -left == left && right < 0 && right + 1 == 0 { panic("integer overflow") }
        if operation == '/' { return left / right }
        return left % right
    }
}

func __sdf_f32(value float32) float32 {
    if math.IsNaN(float64(value)) { return math.Float32frombits(0x7fc00000) }
    return value
}
func __sdf_f64(value float64) float64 {
    if math.IsNaN(value) { return math.Float64frombits(0x7ff8000000000000) }
    return value
}
func __sdf_float_nan(value float64) bool { return math.IsNaN(value) }
func __sdf_float_infinite(value float64) bool { return math.IsInf(value, 0) }
func __sdf_float_finite(value float64) bool { return !math.IsNaN(value) && !math.IsInf(value, 0) }
func __sdf_float_negative(value float64) bool { return !math.IsNaN(value) && math.Signbit(value) }
func __sdf_float_to_integer(value, lower, upper float64) float64 {
    truncated := math.Trunc(value)
    if !(truncated >= lower && truncated < upper) { panic("floating conversion out of range") }
    return truncated
}
func __sdf_character(value uint32) rune {
    converted := rune(value)
    if !utf8.ValidRune(converted) { panic("invalid Unicode scalar") }
    return converted
}
func __sdf_bytes_len(value []byte) uint64 { return uint64(len(value)) }
func __sdf_bytes_read(value []byte, index uint64) byte { return value[index] }
func __sdf_bytes_copy(value []byte) []byte { return append([]byte{}, value...) }
func __sdf_bytes_slice(value []byte, offset, length uint64) []byte {
    size := uint64(len(value))
    if offset > size || length > size - offset { panic("byte slice out of range") }
    return __sdf_bytes_copy(value[offset:offset + length])
}
func __sdf_bytes_concat(left, right []byte) []byte {
    size := len(left) + len(right)
    if size < 0 { panic("byte length overflow") }
    result := make([]byte, size)
    copy(result, left)
    copy(result[len(left):], right)
    return result
}
func __sdf_bytes_equal(left, right []byte) bool {
    if len(left) != len(right) { return false }
    for i := range left { if left[i] != right[i] { return false } }
    return true
}
func __sdf_bytes_allocate(length uint64) []byte {
    if length > __sdf_maxAllocationBytes || length > uint64(^uint(0) >> 1) { panic("byte allocation out of range") }
    return make([]byte, int(length))
}
func __sdf_bytes_buffer_len(value []byte) uint64 { return __sdf_bytes_len(value) }
func __sdf_bytes_buffer_read(index uint64, value []byte) byte { return __sdf_bytes_read(value, index) }
func __sdf_bytes_buffer_write(value []byte, index uint64, item byte) { value[index] = item }
func __sdf_bytes_buffer_slice(value []byte, offset, length uint64) []byte {
    size := uint64(len(value))
    if offset > size || length > size - offset { panic("byte slice out of range") }
    end := offset + length
    return value[offset:end:end]
}
func __sdf_bytes_concat_buffer(left, right []byte) []byte { return __sdf_bytes_concat(left, right) }

func __sdf_maybe_copy[T any](option __sdf_maybe[T], copyItem func(T) T) __sdf_maybe[T] {
    if option.sdf_tag == 0 { return option }
    return __sdf_maybe[T]{sdf_tag: 1, sdf_payload: copyItem(option.sdf_payload)}
}
func __sdf_maybe_copy_plain[T any](option __sdf_maybe[T]) __sdf_maybe[T] {
    if option.sdf_tag == 0 { return option }
    return __sdf_maybe[T]{sdf_tag: 1, sdf_payload: option.sdf_payload}
}
func __sdf_maybe_equal[T any](left __sdf_maybe[T], right __sdf_maybe[T], same func(T,T) bool) bool {
    return left.sdf_tag == right.sdf_tag && (left.sdf_tag == 0 || same(left.sdf_payload,right.sdf_payload))
}
func __sdf_borrow_temporary[T any](value T) *T { return &value }
type __sdf_value_slot[T any] struct {
    local *T
    readNative func() T
    writeNative func(T)
}
func __sdf_bound_slot[T any](value *T) __sdf_value_slot[T] { return __sdf_value_slot[T]{local: value} }
func (slot __sdf_value_slot[T]) read() T {
    if slot.local != nil { return *slot.local }
    return slot.readNative()
}
func (slot __sdf_value_slot[T]) write(value T) {
    if slot.local != nil { *slot.local = value; return }
    slot.writeNative(value)
}
func __sdf_project_slot[A, B any](slot __sdf_value_slot[A], read func(A) B, replace func(A, B) A) __sdf_value_slot[B] {
    return __sdf_value_slot[B]{
        readNative: func() B { return read(slot.read()) },
        writeNative: func(value B) { slot.write(replace(slot.read(), value)) },
    }
}
func __sdf_outcome_copy[T, E any](value __sdf_outcome[T,E], good func(T) T, bad func(E) E) __sdf_outcome[T,E] {
    switch value.sdf_tag {
    case 1: return __sdf_outcome[T,E]{sdf_tag: 1, sdf_success: good(value.sdf_success)}
    case 2: return __sdf_outcome[T,E]{sdf_tag: 2, sdf_failure: bad(value.sdf_failure)}
    default: panic("invalid outcome tag")
    }
}
func __sdf_outcome_equal[T, E any](a,b __sdf_outcome[T,E], good func(T,T) bool, bad func(E,E) bool) bool {
    return a.sdf_tag == b.sdf_tag && ((a.sdf_tag == 1 && good(a.sdf_success,b.sdf_success)) ||
        (a.sdf_tag == 2 && bad(a.sdf_failure,b.sdf_failure)))
}
type __sdf_function_return[T any] struct { token *byte; value T }
type __sdf_control_transfer interface { sdfControlTransfer() }
func (__sdf_function_return[T]) sdfControlTransfer() {}
func __sdf_with_return[T any](body func(*byte) T) (value T) {
    token := new(byte)
    defer func() {
        if reason := recover(); reason != nil {
            if transfer, ok := reason.(__sdf_function_return[T]); ok && transfer.token == token {
                value = transfer.value
                return
            }
            panic(reason)
        }
    }()
    return body(token)
}
type __sdf_loop_transfer struct { token *byte; action uint8 }
func (__sdf_loop_transfer) sdfControlTransfer() {}
func __sdf_loop_phase(token *byte, body func() uint8) (action uint8) {
    defer func() {
        if reason := recover(); reason != nil {
            if transfer, ok := reason.(__sdf_loop_transfer); ok && transfer.token == token {
                action = transfer.action
                return
            }
            panic(reason)
        }
    }()
    return body()
}

const __sdf_maxSequenceElements uint64 = 18446744073709551615
const __sdf_maxAllocationBytes uint64 = 18446744073709551615
func __sdf_seq_len[T any](items []T) uint64 { return uint64(len(items)) }
func __sdf_seq_read[T any](items []T, index uint64) T { return items[index] }
func __sdf_seq_optional[T any](items []T, index uint64) __sdf_maybe[T] {
    if index < uint64(len(items)) { return __sdf_maybe[T]{sdf_tag: 1, sdf_payload: items[index]} }
    return __sdf_maybe[T]{}
}
func __sdf_seq_or_else[T any](items []T, index uint64, otherwise func() T) T {
    if index < uint64(len(items)) { return items[index] }
    return otherwise()
}
func __sdf_seq_generate[T any](count uint64, element func(uint64) T) []T {
    const pointerSize uint64 = 4 << (^uint(0) >> 63)
    if count > uint64(^uint(0) >> 1) || count > __sdf_maxSequenceElements ||
        count > __sdf_maxAllocationBytes / pointerSize { panic("sequence length out of range") }
    items := make([]T, int(count))
    for i := range items { items[i] = element(uint64(i)) }
    return items
}
func __sdf_copy_value[T any](value T) T { return value }
func __sdf_seq_copy[T any](items []T, copyItem func(T) T) []T {
    result := make([]T, len(items))
    for i, item := range items { result[i] = copyItem(item) }
    return result
}
func __sdf_seq_copy_plain[T any](items []T) []T {
    result := make([]T, len(items))
    copy(result, items)
    return result
}
func __sdf_seq_equal[T any](left []T, right []T, same func(T, T) bool) bool {
    if len(left) != len(right) { return false }
    for i, item := range left { if !same(item, right[i]) { return false } }
    return true
}
func __sdf_project_index[T any](values []T, index uint64) *T {
    return &values[index]
}
func __sdf_seq_replace[T any](values []T, index uint64, value T) []T {
    result := append([]T(nil), values...)
    result[index] = value
    return result
}

func __sdf_nominal_equal_92(sdf_left __sdf_public_type_92, sdf_right __sdf_public_type_92) bool {
    return true && ((sdf_left).__sdf_field_93 == (sdf_right).__sdf_field_93) && ((sdf_left).__sdf_field_94 == (sdf_right).__sdf_field_94) && ((sdf_left).__sdf_field_95 == (sdf_right).__sdf_field_95);
  }
func __sdf_nominal_equal_96(sdf_left __sdf_public_type_96, sdf_right __sdf_public_type_96) bool {
    return true && __sdf_nominal_equal_92((sdf_left).__sdf_field_97, (sdf_right).__sdf_field_97) && __sdf_nominal_equal_92((sdf_left).__sdf_field_98, (sdf_right).__sdf_field_98);
  }
func __sdf_nominal_equal_99(sdf_left __sdf_public_type_99, sdf_right __sdf_public_type_99) bool {
    return true && ((sdf_left).__sdf_field_100 == (sdf_right).__sdf_field_100) && ((sdf_left).__sdf_field_101 == (sdf_right).__sdf_field_101) && ((sdf_left).__sdf_field_102 == (sdf_right).__sdf_field_102) && __sdf_maybe_equal((sdf_left).__sdf_field_103, (sdf_right).__sdf_field_103, func(__sdf_a_0 __sdf_public_type_96, __sdf_b_0 __sdf_public_type_96) bool {
    return __sdf_nominal_equal_96(__sdf_a_0, __sdf_b_0);
}) && __sdf_bytes_equal((sdf_left).__sdf_field_104, (sdf_right).__sdf_field_104);
  }
func __sdf_nominal_equal_105(sdf_left __sdf_public_type_105, sdf_right __sdf_public_type_105) bool {
    return true && ((sdf_left).__sdf_field_106 == (sdf_right).__sdf_field_106) && ((sdf_left).__sdf_field_107 == (sdf_right).__sdf_field_107) && ((sdf_left).__sdf_field_108 == (sdf_right).__sdf_field_108);
  }
func __sdf_nominal_equal_109(sdf_left __sdf_public_type_109, sdf_right __sdf_public_type_109) bool {
    return true && ((sdf_left).__sdf_field_110 == (sdf_right).__sdf_field_110) && __sdf_nominal_equal_105((sdf_left).__sdf_field_111, (sdf_right).__sdf_field_111);
  }
func __sdf_nominal_equal_112(sdf_left __sdf_public_type_112, sdf_right __sdf_public_type_112) bool {
    return true && __sdf_nominal_equal_105((sdf_left).__sdf_field_113, (sdf_right).__sdf_field_113) && ((sdf_left).__sdf_field_114 == (sdf_right).__sdf_field_114) && __sdf_seq_equal((sdf_left).__sdf_field_115, (sdf_right).__sdf_field_115, func(__sdf_a_0 __sdf_public_type_99, __sdf_b_0 __sdf_public_type_99) bool {
    return __sdf_nominal_equal_99(__sdf_a_0, __sdf_b_0);
}) && __sdf_seq_equal((sdf_left).__sdf_field_116, (sdf_right).__sdf_field_116, func(__sdf_a_0 __sdf_public_type_109, __sdf_b_0 __sdf_public_type_109) bool {
    return __sdf_nominal_equal_109(__sdf_a_0, __sdf_b_0);
});
  }
func __sdf_public_fn_117(__sdf_p_0 string, __sdf_p_1 []byte, __sdf_p_2 uint64, __sdf_p_3 uint64) __sdf_outcome[__sdf_public_type_99, string] {
    if !utf8.ValidString(__sdf_p_0) { panic("Invalid UTF-8") };
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[__sdf_public_type_99, string] {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_134 = (__sdf_p_0);
    _ = __sdf_local_134;
    var __sdf_local_135 = ("");
    _ = __sdf_local_135;
    return (__sdf_local_134 == __sdf_local_135);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_99, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_99, string]{sdf_tag: 2, sdf_failure: ("invalid-source-id")}});
}
} else {
{
    return struct{}{};
}
}
})());
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_136 = (__sdf_p_2);
    _ = __sdf_local_136;
    var __sdf_local_137 = (__sdf_p_3);
    _ = __sdf_local_137;
    return (__sdf_local_136 > __sdf_local_137);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_99, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_99, string]{sdf_tag: 2, sdf_failure: ("invalid-range")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_138 = (__sdf_p_3);
    _ = __sdf_local_138;
    var __sdf_local_139 = __sdf_bytes_len((__sdf_p_1));
    _ = __sdf_local_139;
    return (__sdf_local_138 > __sdf_local_139);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_99, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_99, string]{sdf_tag: 2, sdf_failure: ("invalid-range")}});
}
} else {
{
    return struct{}{};
}
}
}
}
})());
{
    return __sdf_outcome[__sdf_public_type_99, string]{sdf_tag: 1, sdf_success: (func() __sdf_public_type_99 {
    var __sdf_local_142 = (__sdf_p_0);
    _ = __sdf_local_142;
    var __sdf_local_143 = (__sdf_p_2);
    _ = __sdf_local_143;
    var __sdf_local_144 = (__sdf_p_3);
    _ = __sdf_local_144;
    var __sdf_local_145 = (__sdf_maybe[__sdf_public_type_96]{});
    _ = __sdf_local_145;
    var __sdf_local_146 = __sdf_bytes_slice((__sdf_p_1), (__sdf_p_2), (func() uint64 {
    var __sdf_local_140 = (__sdf_p_3);
    _ = __sdf_local_140;
    var __sdf_local_141 = (__sdf_p_2);
    _ = __sdf_local_141;
    return __sdf_integer_op(__sdf_local_140, __sdf_local_141, '-');
})());
    _ = __sdf_local_146;
    return __sdf_public_type_99{__sdf_field_100: __sdf_local_142, __sdf_field_101: __sdf_local_143, __sdf_field_102: __sdf_local_144, __sdf_field_103: __sdf_local_145, __sdf_field_104: __sdf_local_146};
})()};
}
    });
  }
func __sdf_public_fn_118(__sdf_p_4 []byte, __sdf_p_5 uint64) __sdf_outcome[__sdf_public_type_92, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[__sdf_public_type_92, string] {
    var __sdf_local_6 = __sdf_bytes_len((__sdf_p_4));
    _ = __sdf_local_6;
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_147 = (__sdf_p_5);
    _ = __sdf_local_147;
    var __sdf_local_148 = (__sdf_local_6);
    _ = __sdf_local_148;
    return (__sdf_local_147 > __sdf_local_148);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-range")}});
}
} else {
{
    return struct{}{};
}
}
})());
    var __sdf_local_7 = (uint64(0));
    _ = __sdf_local_7;
    var __sdf_local_8 = (uint64(1));
    _ = __sdf_local_8;
    var __sdf_local_9 = (uint64(1));
    _ = __sdf_local_9;
    var __sdf_local_10 = (__sdf_maybe[__sdf_public_type_92]{});
    _ = __sdf_local_10;
    for ((func() bool {
if ((func() bool {
    var __sdf_local_150 = (__sdf_local_7);
    _ = __sdf_local_150;
    var __sdf_local_151 = (__sdf_local_6);
    _ = __sdf_local_151;
    return (__sdf_local_150 < __sdf_local_151);
})()) {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_152 = (__sdf_local_7);
    _ = __sdf_local_152;
    var __sdf_local_153 = (__sdf_p_5);
    _ = __sdf_local_153;
    return (__sdf_local_152 == __sdf_local_153);
})()) {
    _ = (func() __sdf_maybe[__sdf_public_type_92] {
    var __sdf_local_157 = (__sdf_maybe[__sdf_public_type_92]{sdf_tag: 1, sdf_payload: (func() __sdf_public_type_92 {
    var __sdf_local_154 = (__sdf_p_5);
    _ = __sdf_local_154;
    var __sdf_local_155 = (__sdf_local_8);
    _ = __sdf_local_155;
    var __sdf_local_156 = (__sdf_local_9);
    _ = __sdf_local_156;
    return __sdf_public_type_92{__sdf_field_93: __sdf_local_154, __sdf_field_94: __sdf_local_155, __sdf_field_95: __sdf_local_156};
})()});
    _ = __sdf_local_157;
    __sdf_local_10 = __sdf_local_157;
    return __sdf_local_10;
})();
{
    return struct{}{};
}
} else {
{
    return struct{}{};
}
}
})());
    var __sdf_local_11 = __sdf_bytes_read((__sdf_p_4), (__sdf_local_7));
    _ = __sdf_local_11;
    var __sdf_local_12 = (uint64(1));
    _ = __sdf_local_12;
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_158 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_158;
    var __sdf_local_159 = (int32(128));
    _ = __sdf_local_159;
    return (__sdf_local_158 >= __sdf_local_159);
})()) {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_160 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_160;
    var __sdf_local_161 = (int32(194));
    _ = __sdf_local_161;
    return (__sdf_local_160 >= __sdf_local_161);
})()) {
{
if ((func() bool {
    var __sdf_local_162 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_162;
    var __sdf_local_163 = (int32(223));
    _ = __sdf_local_163;
    return (__sdf_local_162 <= __sdf_local_163);
})()) {
    _ = (func() uint64 {
    var __sdf_local_164 = (uint64(2));
    _ = __sdf_local_164;
    __sdf_local_12 = __sdf_local_164;
    return __sdf_local_12;
})();
{
    return struct{}{};
}
} else {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_165 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_165;
    var __sdf_local_166 = (int32(224));
    _ = __sdf_local_166;
    return (__sdf_local_165 >= __sdf_local_166);
})()) {
{
if ((func() bool {
    var __sdf_local_167 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_167;
    var __sdf_local_168 = (int32(239));
    _ = __sdf_local_168;
    return (__sdf_local_167 <= __sdf_local_168);
})()) {
    _ = (func() uint64 {
    var __sdf_local_169 = (uint64(3));
    _ = __sdf_local_169;
    __sdf_local_12 = __sdf_local_169;
    return __sdf_local_12;
})();
{
    return struct{}{};
}
} else {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_170 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_170;
    var __sdf_local_171 = (int32(240));
    _ = __sdf_local_171;
    return (__sdf_local_170 >= __sdf_local_171);
})()) {
{
if ((func() bool {
    var __sdf_local_172 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_172;
    var __sdf_local_173 = (int32(244));
    _ = __sdf_local_173;
    return (__sdf_local_172 <= __sdf_local_173);
})()) {
    _ = (func() uint64 {
    var __sdf_local_174 = (uint64(4));
    _ = __sdf_local_174;
    __sdf_local_12 = __sdf_local_174;
    return __sdf_local_12;
})();
{
    return struct{}{};
}
} else {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
}
}
} else {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
}
})());
{
    return struct{}{};
}
}
}
} else {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_175 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_175;
    var __sdf_local_176 = (int32(240));
    _ = __sdf_local_176;
    return (__sdf_local_175 >= __sdf_local_176);
})()) {
{
if ((func() bool {
    var __sdf_local_177 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_177;
    var __sdf_local_178 = (int32(244));
    _ = __sdf_local_178;
    return (__sdf_local_177 <= __sdf_local_178);
})()) {
    _ = (func() uint64 {
    var __sdf_local_179 = (uint64(4));
    _ = __sdf_local_179;
    __sdf_local_12 = __sdf_local_179;
    return __sdf_local_12;
})();
{
    return struct{}{};
}
} else {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
}
}
} else {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
}
})());
{
    return struct{}{};
}
}
})());
{
    return struct{}{};
}
}
}
} else {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_180 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_180;
    var __sdf_local_181 = (int32(224));
    _ = __sdf_local_181;
    return (__sdf_local_180 >= __sdf_local_181);
})()) {
{
if ((func() bool {
    var __sdf_local_182 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_182;
    var __sdf_local_183 = (int32(239));
    _ = __sdf_local_183;
    return (__sdf_local_182 <= __sdf_local_183);
})()) {
    _ = (func() uint64 {
    var __sdf_local_184 = (uint64(3));
    _ = __sdf_local_184;
    __sdf_local_12 = __sdf_local_184;
    return __sdf_local_12;
})();
{
    return struct{}{};
}
} else {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_185 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_185;
    var __sdf_local_186 = (int32(240));
    _ = __sdf_local_186;
    return (__sdf_local_185 >= __sdf_local_186);
})()) {
{
if ((func() bool {
    var __sdf_local_187 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_187;
    var __sdf_local_188 = (int32(244));
    _ = __sdf_local_188;
    return (__sdf_local_187 <= __sdf_local_188);
})()) {
    _ = (func() uint64 {
    var __sdf_local_189 = (uint64(4));
    _ = __sdf_local_189;
    __sdf_local_12 = __sdf_local_189;
    return __sdf_local_12;
})();
{
    return struct{}{};
}
} else {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
}
}
} else {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
}
})());
{
    return struct{}{};
}
}
}
} else {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_190 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_190;
    var __sdf_local_191 = (int32(240));
    _ = __sdf_local_191;
    return (__sdf_local_190 >= __sdf_local_191);
})()) {
{
if ((func() bool {
    var __sdf_local_192 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_192;
    var __sdf_local_193 = (int32(244));
    _ = __sdf_local_193;
    return (__sdf_local_192 <= __sdf_local_193);
})()) {
    _ = (func() uint64 {
    var __sdf_local_194 = (uint64(4));
    _ = __sdf_local_194;
    __sdf_local_12 = __sdf_local_194;
    return __sdf_local_12;
})();
{
    return struct{}{};
}
} else {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
}
}
} else {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
}
})());
{
    return struct{}{};
}
}
})());
{
    return struct{}{};
}
}
})());
{
    return struct{}{};
}
} else {
{
    return struct{}{};
}
}
})());
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_197 = (__sdf_local_12);
    _ = __sdf_local_197;
    var __sdf_local_198 = (func() uint64 {
    var __sdf_local_195 = (__sdf_local_6);
    _ = __sdf_local_195;
    var __sdf_local_196 = (__sdf_local_7);
    _ = __sdf_local_196;
    return __sdf_integer_op(__sdf_local_195, __sdf_local_196, '-');
})();
    _ = __sdf_local_198;
    return (__sdf_local_197 > __sdf_local_198);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
    return struct{}{};
}
}
})());
    {
    var __sdf_local_13 = (uint64(1));
    _ = __sdf_local_13;
    for (func() bool {
    var __sdf_local_200 = (__sdf_local_13);
    _ = __sdf_local_200;
    var __sdf_local_201 = (__sdf_local_12);
    _ = __sdf_local_201;
    return (__sdf_local_200 < __sdf_local_201);
})() {
    var __sdf_local_14 = __sdf_bytes_read((__sdf_p_4), (func() uint64 {
    var __sdf_local_202 = (__sdf_local_7);
    _ = __sdf_local_202;
    var __sdf_local_203 = (__sdf_local_13);
    _ = __sdf_local_203;
    return __sdf_integer_op(__sdf_local_202, __sdf_local_203, '+');
})());
    _ = __sdf_local_14;
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_204 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_204;
    var __sdf_local_205 = (int32(128));
    _ = __sdf_local_205;
    return (__sdf_local_204 < __sdf_local_205);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_206 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_206;
    var __sdf_local_207 = (int32(191));
    _ = __sdf_local_207;
    return (__sdf_local_206 > __sdf_local_207);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
    return struct{}{};
}
}
}
}
})());
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_208 = (__sdf_local_13);
    _ = __sdf_local_208;
    var __sdf_local_209 = __sdf_integer_convert[uint64]((int32(1)));
    _ = __sdf_local_209;
    return (__sdf_local_208 == __sdf_local_209);
})()) {
{
if ((func() bool {
    var __sdf_local_210 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_210;
    var __sdf_local_211 = (int32(224));
    _ = __sdf_local_211;
    return (__sdf_local_210 == __sdf_local_211);
})()) {
{
if ((func() bool {
    var __sdf_local_212 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_212;
    var __sdf_local_213 = (int32(160));
    _ = __sdf_local_213;
    return (__sdf_local_212 < __sdf_local_213);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_214 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_214;
    var __sdf_local_215 = (int32(237));
    _ = __sdf_local_215;
    return (__sdf_local_214 == __sdf_local_215);
})()) {
{
if ((func() bool {
    var __sdf_local_216 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_216;
    var __sdf_local_217 = (int32(159));
    _ = __sdf_local_217;
    return (__sdf_local_216 > __sdf_local_217);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_218 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_218;
    var __sdf_local_219 = (int32(240));
    _ = __sdf_local_219;
    return (__sdf_local_218 == __sdf_local_219);
})()) {
{
if ((func() bool {
    var __sdf_local_220 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_220;
    var __sdf_local_221 = (int32(144));
    _ = __sdf_local_221;
    return (__sdf_local_220 < __sdf_local_221);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_222 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_222;
    var __sdf_local_223 = (int32(244));
    _ = __sdf_local_223;
    return (__sdf_local_222 == __sdf_local_223);
})()) {
{
if ((func() bool {
    var __sdf_local_224 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_224;
    var __sdf_local_225 = (int32(143));
    _ = __sdf_local_225;
    return (__sdf_local_224 > __sdf_local_225);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
    return struct{}{};
}
}
}
} else {
{
    return struct{}{};
}
}
}
}
}
} else {
{
if ((func() bool {
    var __sdf_local_226 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_226;
    var __sdf_local_227 = (int32(244));
    _ = __sdf_local_227;
    return (__sdf_local_226 == __sdf_local_227);
})()) {
{
if ((func() bool {
    var __sdf_local_228 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_228;
    var __sdf_local_229 = (int32(143));
    _ = __sdf_local_229;
    return (__sdf_local_228 > __sdf_local_229);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
    return struct{}{};
}
}
}
} else {
{
    return struct{}{};
}
}
}
}
}
}
}
} else {
{
if ((func() bool {
    var __sdf_local_230 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_230;
    var __sdf_local_231 = (int32(240));
    _ = __sdf_local_231;
    return (__sdf_local_230 == __sdf_local_231);
})()) {
{
if ((func() bool {
    var __sdf_local_232 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_232;
    var __sdf_local_233 = (int32(144));
    _ = __sdf_local_233;
    return (__sdf_local_232 < __sdf_local_233);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_234 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_234;
    var __sdf_local_235 = (int32(244));
    _ = __sdf_local_235;
    return (__sdf_local_234 == __sdf_local_235);
})()) {
{
if ((func() bool {
    var __sdf_local_236 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_236;
    var __sdf_local_237 = (int32(143));
    _ = __sdf_local_237;
    return (__sdf_local_236 > __sdf_local_237);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
    return struct{}{};
}
}
}
} else {
{
    return struct{}{};
}
}
}
}
}
} else {
{
if ((func() bool {
    var __sdf_local_238 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_238;
    var __sdf_local_239 = (int32(244));
    _ = __sdf_local_239;
    return (__sdf_local_238 == __sdf_local_239);
})()) {
{
if ((func() bool {
    var __sdf_local_240 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_240;
    var __sdf_local_241 = (int32(143));
    _ = __sdf_local_241;
    return (__sdf_local_240 > __sdf_local_241);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
    return struct{}{};
}
}
}
} else {
{
    return struct{}{};
}
}
}
}
}
}
}
}
}
} else {
{
if ((func() bool {
    var __sdf_local_242 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_242;
    var __sdf_local_243 = (int32(237));
    _ = __sdf_local_243;
    return (__sdf_local_242 == __sdf_local_243);
})()) {
{
if ((func() bool {
    var __sdf_local_244 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_244;
    var __sdf_local_245 = (int32(159));
    _ = __sdf_local_245;
    return (__sdf_local_244 > __sdf_local_245);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_246 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_246;
    var __sdf_local_247 = (int32(240));
    _ = __sdf_local_247;
    return (__sdf_local_246 == __sdf_local_247);
})()) {
{
if ((func() bool {
    var __sdf_local_248 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_248;
    var __sdf_local_249 = (int32(144));
    _ = __sdf_local_249;
    return (__sdf_local_248 < __sdf_local_249);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_250 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_250;
    var __sdf_local_251 = (int32(244));
    _ = __sdf_local_251;
    return (__sdf_local_250 == __sdf_local_251);
})()) {
{
if ((func() bool {
    var __sdf_local_252 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_252;
    var __sdf_local_253 = (int32(143));
    _ = __sdf_local_253;
    return (__sdf_local_252 > __sdf_local_253);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
    return struct{}{};
}
}
}
} else {
{
    return struct{}{};
}
}
}
}
}
} else {
{
if ((func() bool {
    var __sdf_local_254 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_254;
    var __sdf_local_255 = (int32(244));
    _ = __sdf_local_255;
    return (__sdf_local_254 == __sdf_local_255);
})()) {
{
if ((func() bool {
    var __sdf_local_256 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_256;
    var __sdf_local_257 = (int32(143));
    _ = __sdf_local_257;
    return (__sdf_local_256 > __sdf_local_257);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
    return struct{}{};
}
}
}
} else {
{
    return struct{}{};
}
}
}
}
}
}
}
} else {
{
if ((func() bool {
    var __sdf_local_258 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_258;
    var __sdf_local_259 = (int32(240));
    _ = __sdf_local_259;
    return (__sdf_local_258 == __sdf_local_259);
})()) {
{
if ((func() bool {
    var __sdf_local_260 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_260;
    var __sdf_local_261 = (int32(144));
    _ = __sdf_local_261;
    return (__sdf_local_260 < __sdf_local_261);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_262 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_262;
    var __sdf_local_263 = (int32(244));
    _ = __sdf_local_263;
    return (__sdf_local_262 == __sdf_local_263);
})()) {
{
if ((func() bool {
    var __sdf_local_264 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_264;
    var __sdf_local_265 = (int32(143));
    _ = __sdf_local_265;
    return (__sdf_local_264 > __sdf_local_265);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
    return struct{}{};
}
}
}
} else {
{
    return struct{}{};
}
}
}
}
}
} else {
{
if ((func() bool {
    var __sdf_local_266 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_266;
    var __sdf_local_267 = (int32(244));
    _ = __sdf_local_267;
    return (__sdf_local_266 == __sdf_local_267);
})()) {
{
if ((func() bool {
    var __sdf_local_268 = __sdf_integer_convert[int32]((__sdf_local_14));
    _ = __sdf_local_268;
    var __sdf_local_269 = (int32(143));
    _ = __sdf_local_269;
    return (__sdf_local_268 > __sdf_local_269);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("invalid-utf8")}});
}
} else {
{
    return struct{}{};
}
}
}
} else {
{
    return struct{}{};
}
}
}
}
}
}
}
}
}
} else {
{
    return struct{}{};
}
}
})());
    __sdf_local_13 = __sdf_integer_op(__sdf_local_13, uint64(1), '+');
    }
    }
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_270 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_270;
    var __sdf_local_271 = (int32(13));
    _ = __sdf_local_271;
    return (__sdf_local_270 == __sdf_local_271);
})()) {
{
if ((func() bool {
    var __sdf_local_274 = (func() uint64 {
    var __sdf_local_272 = (__sdf_local_7);
    _ = __sdf_local_272;
    var __sdf_local_273 = (uint64(1));
    _ = __sdf_local_273;
    return __sdf_integer_op(__sdf_local_272, __sdf_local_273, '+');
})();
    _ = __sdf_local_274;
    var __sdf_local_275 = (__sdf_local_6);
    _ = __sdf_local_275;
    return (__sdf_local_274 < __sdf_local_275);
})()) {
{
if ((func() bool {
    var __sdf_local_278 = __sdf_integer_convert[int32](__sdf_bytes_read((__sdf_p_4), (func() uint64 {
    var __sdf_local_276 = (__sdf_local_7);
    _ = __sdf_local_276;
    var __sdf_local_277 = (uint64(1));
    _ = __sdf_local_277;
    return __sdf_integer_op(__sdf_local_276, __sdf_local_277, '+');
})()));
    _ = __sdf_local_278;
    var __sdf_local_279 = (int32(10));
    _ = __sdf_local_279;
    return (__sdf_local_278 == __sdf_local_279);
})()) {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_282 = (__sdf_p_5);
    _ = __sdf_local_282;
    var __sdf_local_283 = (func() uint64 {
    var __sdf_local_280 = (__sdf_local_7);
    _ = __sdf_local_280;
    var __sdf_local_281 = (uint64(1));
    _ = __sdf_local_281;
    return __sdf_integer_op(__sdf_local_280, __sdf_local_281, '+');
})();
    _ = __sdf_local_283;
    return (__sdf_local_282 == __sdf_local_283);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("crlf-interior")}});
}
} else {
{
    return struct{}{};
}
}
})());
    _ = (func() uint64 {
    var __sdf_local_286 = (func() uint64 {
    var __sdf_local_284 = (__sdf_local_7);
    _ = __sdf_local_284;
    var __sdf_local_285 = (uint64(2));
    _ = __sdf_local_285;
    return __sdf_integer_op(__sdf_local_284, __sdf_local_285, '+');
})();
    _ = __sdf_local_286;
    __sdf_local_7 = __sdf_local_286;
    return __sdf_local_7;
})();
    _ = (func() uint64 {
    var __sdf_local_289 = (func() uint64 {
    var __sdf_local_287 = (__sdf_local_8);
    _ = __sdf_local_287;
    var __sdf_local_288 = (uint64(1));
    _ = __sdf_local_288;
    return __sdf_integer_op(__sdf_local_287, __sdf_local_288, '+');
})();
    _ = __sdf_local_289;
    __sdf_local_8 = __sdf_local_289;
    return __sdf_local_8;
})();
    _ = (func() uint64 {
    var __sdf_local_290 = (uint64(1));
    _ = __sdf_local_290;
    __sdf_local_9 = __sdf_local_290;
    return __sdf_local_9;
})();
{
    return struct{}{};
}
} else {
    _ = (func() uint64 {
    var __sdf_local_293 = (func() uint64 {
    var __sdf_local_291 = (__sdf_local_7);
    _ = __sdf_local_291;
    var __sdf_local_292 = (__sdf_local_12);
    _ = __sdf_local_292;
    return __sdf_integer_op(__sdf_local_291, __sdf_local_292, '+');
})();
    _ = __sdf_local_293;
    __sdf_local_7 = __sdf_local_293;
    return __sdf_local_7;
})();
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_294 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_294;
    var __sdf_local_295 = (int32(10));
    _ = __sdf_local_295;
    return (__sdf_local_294 == __sdf_local_295);
})()) {
    _ = (func() uint64 {
    var __sdf_local_298 = (func() uint64 {
    var __sdf_local_296 = (__sdf_local_8);
    _ = __sdf_local_296;
    var __sdf_local_297 = (uint64(1));
    _ = __sdf_local_297;
    return __sdf_integer_op(__sdf_local_296, __sdf_local_297, '+');
})();
    _ = __sdf_local_298;
    __sdf_local_8 = __sdf_local_298;
    return __sdf_local_8;
})();
    _ = (func() uint64 {
    var __sdf_local_299 = (uint64(1));
    _ = __sdf_local_299;
    __sdf_local_9 = __sdf_local_299;
    return __sdf_local_9;
})();
{
    return struct{}{};
}
} else {
    _ = (func() uint64 {
    var __sdf_local_302 = (func() uint64 {
    var __sdf_local_300 = (__sdf_local_9);
    _ = __sdf_local_300;
    var __sdf_local_301 = (uint64(1));
    _ = __sdf_local_301;
    return __sdf_integer_op(__sdf_local_300, __sdf_local_301, '+');
})();
    _ = __sdf_local_302;
    __sdf_local_9 = __sdf_local_302;
    return __sdf_local_9;
})();
{
    return struct{}{};
}
}
})());
{
    return struct{}{};
}
}
}
} else {
    _ = (func() uint64 {
    var __sdf_local_305 = (func() uint64 {
    var __sdf_local_303 = (__sdf_local_7);
    _ = __sdf_local_303;
    var __sdf_local_304 = (__sdf_local_12);
    _ = __sdf_local_304;
    return __sdf_integer_op(__sdf_local_303, __sdf_local_304, '+');
})();
    _ = __sdf_local_305;
    __sdf_local_7 = __sdf_local_305;
    return __sdf_local_7;
})();
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_306 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_306;
    var __sdf_local_307 = (int32(10));
    _ = __sdf_local_307;
    return (__sdf_local_306 == __sdf_local_307);
})()) {
    _ = (func() uint64 {
    var __sdf_local_310 = (func() uint64 {
    var __sdf_local_308 = (__sdf_local_8);
    _ = __sdf_local_308;
    var __sdf_local_309 = (uint64(1));
    _ = __sdf_local_309;
    return __sdf_integer_op(__sdf_local_308, __sdf_local_309, '+');
})();
    _ = __sdf_local_310;
    __sdf_local_8 = __sdf_local_310;
    return __sdf_local_8;
})();
    _ = (func() uint64 {
    var __sdf_local_311 = (uint64(1));
    _ = __sdf_local_311;
    __sdf_local_9 = __sdf_local_311;
    return __sdf_local_9;
})();
{
    return struct{}{};
}
} else {
    _ = (func() uint64 {
    var __sdf_local_314 = (func() uint64 {
    var __sdf_local_312 = (__sdf_local_9);
    _ = __sdf_local_312;
    var __sdf_local_313 = (uint64(1));
    _ = __sdf_local_313;
    return __sdf_integer_op(__sdf_local_312, __sdf_local_313, '+');
})();
    _ = __sdf_local_314;
    __sdf_local_9 = __sdf_local_314;
    return __sdf_local_9;
})();
{
    return struct{}{};
}
}
})());
{
    return struct{}{};
}
}
}
} else {
    _ = (func() uint64 {
    var __sdf_local_317 = (func() uint64 {
    var __sdf_local_315 = (__sdf_local_7);
    _ = __sdf_local_315;
    var __sdf_local_316 = (__sdf_local_12);
    _ = __sdf_local_316;
    return __sdf_integer_op(__sdf_local_315, __sdf_local_316, '+');
})();
    _ = __sdf_local_317;
    __sdf_local_7 = __sdf_local_317;
    return __sdf_local_7;
})();
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_318 = __sdf_integer_convert[int32]((__sdf_local_11));
    _ = __sdf_local_318;
    var __sdf_local_319 = (int32(10));
    _ = __sdf_local_319;
    return (__sdf_local_318 == __sdf_local_319);
})()) {
    _ = (func() uint64 {
    var __sdf_local_322 = (func() uint64 {
    var __sdf_local_320 = (__sdf_local_8);
    _ = __sdf_local_320;
    var __sdf_local_321 = (uint64(1));
    _ = __sdf_local_321;
    return __sdf_integer_op(__sdf_local_320, __sdf_local_321, '+');
})();
    _ = __sdf_local_322;
    __sdf_local_8 = __sdf_local_322;
    return __sdf_local_8;
})();
    _ = (func() uint64 {
    var __sdf_local_323 = (uint64(1));
    _ = __sdf_local_323;
    __sdf_local_9 = __sdf_local_323;
    return __sdf_local_9;
})();
{
    return struct{}{};
}
} else {
    _ = (func() uint64 {
    var __sdf_local_326 = (func() uint64 {
    var __sdf_local_324 = (__sdf_local_9);
    _ = __sdf_local_324;
    var __sdf_local_325 = (uint64(1));
    _ = __sdf_local_325;
    return __sdf_integer_op(__sdf_local_324, __sdf_local_325, '+');
})();
    _ = __sdf_local_326;
    __sdf_local_9 = __sdf_local_326;
    return __sdf_local_9;
})();
{
    return struct{}{};
}
}
})());
{
    return struct{}{};
}
}
})());
{
    return true;
}
} else {
{
    return false;
}
}
})()) {
    }
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_327 = (__sdf_local_7);
    _ = __sdf_local_327;
    var __sdf_local_328 = (__sdf_p_5);
    _ = __sdf_local_328;
    return (__sdf_local_327 == __sdf_local_328);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 1, sdf_success: (func() __sdf_public_type_92 {
    var __sdf_local_329 = (__sdf_p_5);
    _ = __sdf_local_329;
    var __sdf_local_330 = (__sdf_local_8);
    _ = __sdf_local_330;
    var __sdf_local_331 = (__sdf_local_9);
    _ = __sdf_local_331;
    return __sdf_public_type_92{__sdf_field_93: __sdf_local_329, __sdf_field_94: __sdf_local_330, __sdf_field_95: __sdf_local_331};
})()}});
}
} else {
{
    return struct{}{};
}
}
})());
    _ = (func() struct{} {
    var __sdf_match_2896 = (__sdf_local_10);
    _ = __sdf_match_2896;
switch ((__sdf_match_2896).sdf_tag) {
case 1: {
    var __sdf_local_15 = (__sdf_match_2896).sdf_payload;
    _ = __sdf_local_15;
    {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 1, sdf_success: (__sdf_local_15)}});
}
    }
}
case 0: {
    {
    }
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_92, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_92, string]{sdf_tag: 2, sdf_failure: ("utf8-boundary")}});
}
}
}
panic("invalid match tag");
})();
    panic("unreachable transfer");
    });
  }
func __sdf_public_fn_119(__sdf_p_16 string, __sdf_p_17 []byte, __sdf_p_18 uint64, __sdf_p_19 uint64) __sdf_outcome[__sdf_public_type_99, string] {
    if !utf8.ValidString(__sdf_p_16) { panic("Invalid UTF-8") };
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[__sdf_public_type_99, string] {
    var __sdf_local_22 = (func() __sdf_public_type_99 {
    var __sdf_match_2 = __sdf_public_fn_117((__sdf_p_16), ((__sdf_p_17)), ((__sdf_p_18)), ((__sdf_p_19)));
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var __sdf_local_20 = (__sdf_match_2).sdf_success;
    _ = __sdf_local_20;
{
    return __sdf_local_20;
}
}
case 2: {
    var __sdf_local_21 = (__sdf_match_2).sdf_failure;
    _ = __sdf_local_21;
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_99, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_99, string]{sdf_tag: 2, sdf_failure: (__sdf_local_21)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_22;
    var __sdf_local_25 = (func() __sdf_public_type_92 {
    var __sdf_match_55 = __sdf_public_fn_118(((__sdf_p_17)), ((__sdf_p_18)));
    _ = __sdf_match_55;
switch ((__sdf_match_55).sdf_tag) {
case 1: {
    var __sdf_local_23 = (__sdf_match_55).sdf_success;
    _ = __sdf_local_23;
{
    return __sdf_local_23;
}
}
case 2: {
    var __sdf_local_24 = (__sdf_match_55).sdf_failure;
    _ = __sdf_local_24;
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_99, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_99, string]{sdf_tag: 2, sdf_failure: (__sdf_local_24)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_25;
    var __sdf_local_28 = (func() __sdf_public_type_92 {
    var __sdf_match_94 = __sdf_public_fn_118((__sdf_p_17), ((__sdf_p_19)));
    _ = __sdf_match_94;
switch ((__sdf_match_94).sdf_tag) {
case 1: {
    var __sdf_local_26 = (__sdf_match_94).sdf_success;
    _ = __sdf_local_26;
{
    return __sdf_local_26;
}
}
case 2: {
    var __sdf_local_27 = (__sdf_match_94).sdf_failure;
    _ = __sdf_local_27;
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_99, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_99, string]{sdf_tag: 2, sdf_failure: (__sdf_local_27)}});
}
}
}
panic("invalid match tag");
})();
    _ = __sdf_local_28;
{
    return __sdf_outcome[__sdf_public_type_99, string]{sdf_tag: 1, sdf_success: (func() __sdf_public_type_99 {
    var __sdf_local_336 = (func() string {
    var __sdf_local_332 = (__sdf_local_22);
    _ = __sdf_local_332;
    return (__sdf_local_332).__sdf_field_100;
})();
    _ = __sdf_local_336;
    var __sdf_local_337 = (__sdf_p_18);
    _ = __sdf_local_337;
    var __sdf_local_338 = (__sdf_p_19);
    _ = __sdf_local_338;
    var __sdf_local_339 = (__sdf_maybe[__sdf_public_type_96]{sdf_tag: 1, sdf_payload: (func() __sdf_public_type_96 {
    var __sdf_local_333 = (__sdf_local_25);
    _ = __sdf_local_333;
    var __sdf_local_334 = (__sdf_local_28);
    _ = __sdf_local_334;
    return __sdf_public_type_96{__sdf_field_97: __sdf_local_333, __sdf_field_98: __sdf_local_334};
})()});
    _ = __sdf_local_339;
    var __sdf_local_340 = (func() []byte {
    var __sdf_local_335 = (__sdf_local_22);
    _ = __sdf_local_335;
    return __sdf_bytes_copy((__sdf_local_335).__sdf_field_104);
})();
    _ = __sdf_local_340;
    return __sdf_public_type_99{__sdf_field_100: __sdf_local_336, __sdf_field_101: __sdf_local_337, __sdf_field_102: __sdf_local_338, __sdf_field_103: __sdf_local_339, __sdf_field_104: __sdf_local_340};
})()};
}
    });
  }
func __sdf_public_fn_120(__sdf_p_29 __sdf_public_type_99) __sdf_public_type_99 {
{
    var __sdf_local_346 = (func() string {
    var __sdf_local_341 = (__sdf_p_29);
    _ = __sdf_local_341;
    return (__sdf_local_341).__sdf_field_100;
})();
    _ = __sdf_local_346;
    var __sdf_local_347 = (func() uint64 {
    var __sdf_local_342 = (__sdf_p_29);
    _ = __sdf_local_342;
    return (__sdf_local_342).__sdf_field_101;
})();
    _ = __sdf_local_347;
    var __sdf_local_348 = (func() uint64 {
    var __sdf_local_343 = (__sdf_p_29);
    _ = __sdf_local_343;
    return (__sdf_local_343).__sdf_field_102;
})();
    _ = __sdf_local_348;
    var __sdf_local_349 = (func() __sdf_maybe[__sdf_public_type_96] {
    var __sdf_local_344 = (__sdf_p_29);
    _ = __sdf_local_344;
    return __sdf_maybe_copy_plain((__sdf_local_344).__sdf_field_103);
})();
    _ = __sdf_local_349;
    var __sdf_local_350 = __sdf_bytes_copy((func() []byte {
    var __sdf_local_345 = (__sdf_p_29);
    _ = __sdf_local_345;
    return __sdf_bytes_copy((__sdf_local_345).__sdf_field_104);
})());
    _ = __sdf_local_350;
    return __sdf_public_type_99{__sdf_field_100: __sdf_local_346, __sdf_field_101: __sdf_local_347, __sdf_field_102: __sdf_local_348, __sdf_field_103: __sdf_local_349, __sdf_field_104: __sdf_local_350};
}
  }
func __sdf_public_fn_121(__sdf_p_30 *__sdf_public_type_105) bool {
{
if ((func() bool {
    var __sdf_local_351 = (((*__sdf_p_30)).__sdf_field_106);
    _ = __sdf_local_351;
    var __sdf_local_352 = ("");
    _ = __sdf_local_352;
    return (__sdf_local_351 == __sdf_local_352);
})()) {
{
    return true;
}
} else {
{
if ((func() bool {
    var __sdf_local_353 = (((*__sdf_p_30)).__sdf_field_107);
    _ = __sdf_local_353;
    var __sdf_local_354 = ("");
    _ = __sdf_local_354;
    return (__sdf_local_353 == __sdf_local_354);
})()) {
{
    return true;
}
} else {
{
if ((func() bool {
    var __sdf_local_355 = (((*__sdf_p_30)).__sdf_field_108);
    _ = __sdf_local_355;
    var __sdf_local_356 = ("");
    _ = __sdf_local_356;
    return (__sdf_local_355 == __sdf_local_356);
})()) {
{
    return true;
}
} else {
{
    return false;
}
}
}
}
}
}
}
  }
func __sdf_public_fn_122(__sdf_p_31 *__sdf_public_type_105, __sdf_p_32 *__sdf_public_type_105) bool {
{
if ((func() bool {
    var __sdf_local_357 = (((*__sdf_p_31)).__sdf_field_106);
    _ = __sdf_local_357;
    var __sdf_local_358 = (((*__sdf_p_32)).__sdf_field_106);
    _ = __sdf_local_358;
    return (__sdf_local_357 == __sdf_local_358);
})()) {
{
if ((func() bool {
    var __sdf_local_359 = (((*__sdf_p_31)).__sdf_field_107);
    _ = __sdf_local_359;
    var __sdf_local_360 = (((*__sdf_p_32)).__sdf_field_107);
    _ = __sdf_local_360;
    return (__sdf_local_359 == __sdf_local_360);
})()) {
{
if ((func() bool {
    var __sdf_local_361 = (((*__sdf_p_31)).__sdf_field_108);
    _ = __sdf_local_361;
    var __sdf_local_362 = (((*__sdf_p_32)).__sdf_field_108);
    _ = __sdf_local_362;
    return (__sdf_local_361 == __sdf_local_362);
})()) {
{
    return true;
}
} else {
{
    return false;
}
}
}
} else {
{
    return false;
}
}
}
} else {
{
    return false;
}
}
}
  }
func __sdf_public_fn_123(__sdf_p_33 string, __sdf_p_34 string, __sdf_p_35 string) __sdf_outcome[__sdf_public_type_105, string] {
    if !utf8.ValidString(__sdf_p_33) { panic("Invalid UTF-8") };
    if !utf8.ValidString(__sdf_p_34) { panic("Invalid UTF-8") };
    if !utf8.ValidString(__sdf_p_35) { panic("Invalid UTF-8") };
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[__sdf_public_type_105, string] {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_363 = (__sdf_p_33);
    _ = __sdf_local_363;
    var __sdf_local_364 = ("");
    _ = __sdf_local_364;
    return (__sdf_local_363 == __sdf_local_364);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_105, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_105, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_365 = (__sdf_p_34);
    _ = __sdf_local_365;
    var __sdf_local_366 = ("");
    _ = __sdf_local_366;
    return (__sdf_local_365 == __sdf_local_366);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_105, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_105, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_367 = (__sdf_p_35);
    _ = __sdf_local_367;
    var __sdf_local_368 = ("");
    _ = __sdf_local_368;
    return (__sdf_local_367 == __sdf_local_368);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_105, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_105, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
    return struct{}{};
}
}
}
}
}
}
})());
{
    return __sdf_outcome[__sdf_public_type_105, string]{sdf_tag: 1, sdf_success: (func() __sdf_public_type_105 {
    var __sdf_local_369 = (__sdf_p_33);
    _ = __sdf_local_369;
    var __sdf_local_370 = (__sdf_p_34);
    _ = __sdf_local_370;
    var __sdf_local_371 = (__sdf_p_35);
    _ = __sdf_local_371;
    return __sdf_public_type_105{__sdf_field_106: __sdf_local_369, __sdf_field_107: __sdf_local_370, __sdf_field_108: __sdf_local_371};
})()};
}
    });
  }
func __sdf_public_fn_124(__sdf_p_36 string, __sdf_p_37 __sdf_public_type_105) __sdf_outcome[__sdf_public_type_109, string] {
    if !utf8.ValidString(__sdf_p_36) { panic("Invalid UTF-8") };
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[__sdf_public_type_109, string] {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_372 = (__sdf_p_36);
    _ = __sdf_local_372;
    var __sdf_local_373 = ("");
    _ = __sdf_local_373;
    return (__sdf_local_372 == __sdf_local_373);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_109, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_109, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_375 = (func() string {
    var __sdf_local_374 = (__sdf_p_37);
    _ = __sdf_local_374;
    return (__sdf_local_374).__sdf_field_106;
})();
    _ = __sdf_local_375;
    var __sdf_local_376 = ("");
    _ = __sdf_local_376;
    return (__sdf_local_375 == __sdf_local_376);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_109, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_109, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_378 = (func() string {
    var __sdf_local_377 = (__sdf_p_37);
    _ = __sdf_local_377;
    return (__sdf_local_377).__sdf_field_107;
})();
    _ = __sdf_local_378;
    var __sdf_local_379 = ("");
    _ = __sdf_local_379;
    return (__sdf_local_378 == __sdf_local_379);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_109, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_109, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_381 = (func() string {
    var __sdf_local_380 = (__sdf_p_37);
    _ = __sdf_local_380;
    return (__sdf_local_380).__sdf_field_108;
})();
    _ = __sdf_local_381;
    var __sdf_local_382 = ("");
    _ = __sdf_local_382;
    return (__sdf_local_381 == __sdf_local_382);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_109, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_109, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
    return struct{}{};
}
}
}
}
}
}
}
}
})());
{
    return __sdf_outcome[__sdf_public_type_109, string]{sdf_tag: 1, sdf_success: (func() __sdf_public_type_109 {
    var __sdf_local_383 = (__sdf_p_36);
    _ = __sdf_local_383;
    var __sdf_local_384 = (__sdf_p_37);
    _ = __sdf_local_384;
    return __sdf_public_type_109{__sdf_field_110: __sdf_local_383, __sdf_field_111: __sdf_local_384};
})()};
}
    });
  }
func __sdf_public_fn_125(__sdf_p_38 __sdf_public_type_105, __sdf_p_39 string, __sdf_p_40 []__sdf_public_type_99, __sdf_p_41 []__sdf_public_type_109) __sdf_outcome[__sdf_public_type_112, string] {
    if !utf8.ValidString(__sdf_p_39) { panic("Invalid UTF-8") };
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[__sdf_public_type_112, string] {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_386 = (func() string {
    var __sdf_local_385 = (__sdf_p_38);
    _ = __sdf_local_385;
    return (__sdf_local_385).__sdf_field_106;
})();
    _ = __sdf_local_386;
    var __sdf_local_387 = ("");
    _ = __sdf_local_387;
    return (__sdf_local_386 == __sdf_local_387);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_112, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_112, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_389 = (func() string {
    var __sdf_local_388 = (__sdf_p_38);
    _ = __sdf_local_388;
    return (__sdf_local_388).__sdf_field_107;
})();
    _ = __sdf_local_389;
    var __sdf_local_390 = ("");
    _ = __sdf_local_390;
    return (__sdf_local_389 == __sdf_local_390);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_112, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_112, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_392 = (func() string {
    var __sdf_local_391 = (__sdf_p_38);
    _ = __sdf_local_391;
    return (__sdf_local_391).__sdf_field_108;
})();
    _ = __sdf_local_392;
    var __sdf_local_393 = ("");
    _ = __sdf_local_393;
    return (__sdf_local_392 == __sdf_local_393);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_112, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_112, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_394 = (__sdf_p_39);
    _ = __sdf_local_394;
    var __sdf_local_395 = ("");
    _ = __sdf_local_395;
    return (__sdf_local_394 == __sdf_local_395);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[__sdf_public_type_112, string]]{__sdf_return_token, __sdf_outcome[__sdf_public_type_112, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
    return struct{}{};
}
}
}
}
}
}
}
}
})());
{
    return __sdf_outcome[__sdf_public_type_112, string]{sdf_tag: 1, sdf_success: (func() __sdf_public_type_112 {
    var __sdf_local_396 = (__sdf_p_38);
    _ = __sdf_local_396;
    var __sdf_local_397 = (__sdf_p_39);
    _ = __sdf_local_397;
    var __sdf_local_398 = (__sdf_p_40);
    _ = __sdf_local_398;
    var __sdf_local_399 = (__sdf_p_41);
    _ = __sdf_local_399;
    return __sdf_public_type_112{__sdf_field_113: __sdf_local_396, __sdf_field_114: __sdf_local_397, __sdf_field_115: __sdf_local_398, __sdf_field_116: __sdf_local_399};
})()};
}
    });
  }
func __sdf_public_fn_126(__sdf_p_42 *[]__sdf_public_type_112, __sdf_p_43 *__sdf_public_type_105, __sdf_p_44 *uint64) __sdf_maybe[uint64] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_maybe[uint64] {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_400 = ((*__sdf_p_44));
    _ = __sdf_local_400;
    var __sdf_local_401 = (__sdf_seq_len((*__sdf_p_42)));
    _ = __sdf_local_401;
    return (__sdf_local_400 > __sdf_local_401);
})()) {
{
    panic(__sdf_function_return[__sdf_maybe[uint64]]{__sdf_return_token, __sdf_maybe[uint64]{}});
}
} else {
{
    return struct{}{};
}
}
})());
    {
    var __sdf_local_45 = (uint64(0));
    _ = __sdf_local_45;
    for (func() bool {
    var __sdf_local_403 = (__sdf_local_45);
    _ = __sdf_local_403;
    var __sdf_local_404 = ((*__sdf_p_44));
    _ = __sdf_local_404;
    return (__sdf_local_403 < __sdf_local_404);
})() {
    var __sdf_local_46 = ((func() __sdf_public_type_105 {
    var __sdf_local_407 = (func() __sdf_public_type_112 {
    var __sdf_local_405 = (__sdf_seq_copy_plain((*__sdf_p_42)));
    _ = __sdf_local_405;
    var __sdf_local_406 = (__sdf_local_45);
    _ = __sdf_local_406;
    return __sdf_seq_read(__sdf_local_405, __sdf_local_406);
})();
    _ = __sdf_local_407;
    return (__sdf_local_407).__sdf_field_113;
})());
    _ = __sdf_local_46;
    _ = ((func() struct{} {
if (__sdf_public_fn_122(&__sdf_local_46, &(*__sdf_p_43))) {
{
    panic(__sdf_function_return[__sdf_maybe[uint64]]{__sdf_return_token, __sdf_maybe[uint64]{sdf_tag: 1, sdf_payload: (__sdf_local_45)}});
}
} else {
{
    return struct{}{};
}
}
})());
    __sdf_local_45 = __sdf_integer_op(__sdf_local_45, uint64(1), '+');
    }
    }
{
    return __sdf_maybe[uint64]{};
}
    });
  }
func __sdf_public_fn_127(__sdf_p_47 *[]string, __sdf_p_48 *string) bool {
    if !utf8.ValidString((*__sdf_p_48)) { panic("Invalid UTF-8") };
    return __sdf_with_return(func(__sdf_return_token *byte) bool {
    for _, __sdf_each_49 := range (__sdf_seq_copy_plain((*__sdf_p_47))) {
    var __sdf_local_49 = __sdf_each_49;
    _ = __sdf_local_49;
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_409 = (__sdf_local_49);
    _ = __sdf_local_409;
    var __sdf_local_410 = ((*__sdf_p_48));
    _ = __sdf_local_410;
    return (__sdf_local_409 == __sdf_local_410);
})()) {
{
    panic(__sdf_function_return[bool]{__sdf_return_token, true});
}
} else {
{
    return struct{}{};
}
}
})());
    }
{
    return false;
}
    });
  }
func __sdf_public_fn_128(__sdf_p_50 []__sdf_public_type_112, __sdf_p_51 uint64, __sdf_p_52 uint64) __sdf_outcome[bool, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[bool, string] {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_412 = (func() uint64 {
    var __sdf_local_411 = (__sdf_p_50);
    _ = __sdf_local_411;
    return __sdf_seq_len(__sdf_local_411);
})();
    _ = __sdf_local_412;
    var __sdf_local_413 = (__sdf_p_51);
    _ = __sdf_local_413;
    return (__sdf_local_412 > __sdf_local_413);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[bool, string]]{__sdf_return_token, __sdf_outcome[bool, string]{sdf_tag: 2, sdf_failure: ("entry-limit")}});
}
} else {
{
    return struct{}{};
}
}
})());
    var __sdf_local_53 = (uint64(0));
    _ = __sdf_local_53;
    {
    var __sdf_local_54 = (uint64(0));
    _ = __sdf_local_54;
    for (func() bool {
    var __sdf_local_416 = (__sdf_local_54);
    _ = __sdf_local_416;
    var __sdf_local_417 = (func() uint64 {
    var __sdf_local_415 = (__sdf_p_50);
    _ = __sdf_local_415;
    return __sdf_seq_len(__sdf_local_415);
})();
    _ = __sdf_local_417;
    return (__sdf_local_416 < __sdf_local_417);
})() {
    var __sdf_local_55 = ((func() __sdf_public_type_112 {
    var __sdf_local_418 = (__sdf_p_50);
    _ = __sdf_local_418;
    var __sdf_local_419 = (__sdf_local_54);
    _ = __sdf_local_419;
    return __sdf_seq_read(__sdf_local_418, __sdf_local_419);
})());
    _ = __sdf_local_55;
    _ = ((func() struct{} {
if (__sdf_public_fn_121(__sdf_borrow_temporary((__sdf_local_55).__sdf_field_113))) {
{
    panic(__sdf_function_return[__sdf_outcome[bool, string]]{__sdf_return_token, __sdf_outcome[bool, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
if ((func() bool {
    var __sdf_local_421 = (func() string {
    var __sdf_local_420 = (__sdf_local_55);
    _ = __sdf_local_420;
    return (__sdf_local_420).__sdf_field_114;
})();
    _ = __sdf_local_421;
    var __sdf_local_422 = ("");
    _ = __sdf_local_422;
    return (__sdf_local_421 == __sdf_local_422);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[bool, string]]{__sdf_return_token, __sdf_outcome[bool, string]{sdf_tag: 2, sdf_failure: ("invalid-identity")}});
}
} else {
{
    return struct{}{};
}
}
}
}
})());
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_match_189 = __sdf_public_fn_126(&__sdf_p_50, __sdf_borrow_temporary((__sdf_local_55).__sdf_field_113), &__sdf_local_54);
    _ = __sdf_match_189;
switch ((__sdf_match_189).sdf_tag) {
case 1: {
    return true;
}
case 0: {
    return false;
}
}
panic("invalid match tag");
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[bool, string]]{__sdf_return_token, __sdf_outcome[bool, string]{sdf_tag: 2, sdf_failure: ("duplicate-element")}});
}
} else {
{
    return struct{}{};
}
}
})());
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_427 = (func() uint64 {
    var __sdf_local_424 = (func() []__sdf_public_type_109 {
    var __sdf_local_423 = (__sdf_local_55);
    _ = __sdf_local_423;
    return __sdf_seq_copy_plain((__sdf_local_423).__sdf_field_116);
})();
    _ = __sdf_local_424;
    return __sdf_seq_len(__sdf_local_424);
})();
    _ = __sdf_local_427;
    var __sdf_local_428 = (func() uint64 {
    var __sdf_local_425 = (__sdf_p_52);
    _ = __sdf_local_425;
    var __sdf_local_426 = (__sdf_local_53);
    _ = __sdf_local_426;
    return __sdf_integer_op(__sdf_local_425, __sdf_local_426, '-');
})();
    _ = __sdf_local_428;
    return (__sdf_local_427 > __sdf_local_428);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[bool, string]]{__sdf_return_token, __sdf_outcome[bool, string]{sdf_tag: 2, sdf_failure: ("link-limit")}});
}
} else {
{
    return struct{}{};
}
}
})());
    _ = (func() uint64 {
    var __sdf_local_433 = (func() uint64 {
    var __sdf_local_431 = (__sdf_local_53);
    _ = __sdf_local_431;
    var __sdf_local_432 = (func() uint64 {
    var __sdf_local_430 = (func() []__sdf_public_type_109 {
    var __sdf_local_429 = (__sdf_local_55);
    _ = __sdf_local_429;
    return __sdf_seq_copy_plain((__sdf_local_429).__sdf_field_116);
})();
    _ = __sdf_local_430;
    return __sdf_seq_len(__sdf_local_430);
})();
    _ = __sdf_local_432;
    return __sdf_integer_op(__sdf_local_431, __sdf_local_432, '+');
})();
    _ = __sdf_local_433;
    __sdf_local_53 = __sdf_local_433;
    return __sdf_local_53;
})();
    for _, __sdf_each_56 := range (func() []__sdf_public_type_109 {
    var __sdf_local_434 = (__sdf_local_55);
    _ = __sdf_local_434;
    return __sdf_seq_copy_plain((__sdf_local_434).__sdf_field_116);
})() {
    var __sdf_local_56 = __sdf_each_56;
    _ = __sdf_local_56;
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_437 = (func() string {
    var __sdf_local_436 = (__sdf_local_56);
    _ = __sdf_local_436;
    return (__sdf_local_436).__sdf_field_110;
})();
    _ = __sdf_local_437;
    var __sdf_local_438 = ("");
    _ = __sdf_local_438;
    return (__sdf_local_437 == __sdf_local_438);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[bool, string]]{__sdf_return_token, __sdf_outcome[bool, string]{sdf_tag: 2, sdf_failure: ("invalid-role")}});
}
} else {
{
    return struct{}{};
}
}
})());
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_match_396 = __sdf_public_fn_126(&__sdf_p_50, __sdf_borrow_temporary((__sdf_local_56).__sdf_field_111), &__sdf_local_54);
    _ = __sdf_match_396;
switch ((__sdf_match_396).sdf_tag) {
case 1: {
    return true;
}
case 0: {
    return false;
}
}
panic("invalid match tag");
})()) {
{
    return struct{}{};
}
} else {
{
    panic(__sdf_function_return[__sdf_outcome[bool, string]]{__sdf_return_token, __sdf_outcome[bool, string]{sdf_tag: 2, sdf_failure: ("parent-not-earlier")}});
}
}
})());
    }
    __sdf_local_54 = __sdf_integer_op(__sdf_local_54, uint64(1), '+');
    }
    }
{
    return __sdf_outcome[bool, string]{sdf_tag: 1, sdf_success: (true)};
}
    });
  }
func __sdf_public_fn_129(__sdf_p_57 *[]__sdf_public_type_105, __sdf_p_58 *[]__sdf_public_type_105) []__sdf_public_type_105 {
{
    return __sdf_seq_generate((func() uint64 {
    var __sdf_local_439 = (__sdf_seq_len((*__sdf_p_57)));
    _ = __sdf_local_439;
    var __sdf_local_440 = (__sdf_seq_len((*__sdf_p_58)));
    _ = __sdf_local_440;
    return __sdf_integer_op(__sdf_local_439, __sdf_local_440, '+');
})(), func(__sdf_local_59 uint64) __sdf_public_type_105 {
{
if ((func() bool {
    var __sdf_local_441 = (__sdf_local_59);
    _ = __sdf_local_441;
    var __sdf_local_442 = (__sdf_seq_len((*__sdf_p_57)));
    _ = __sdf_local_442;
    return (__sdf_local_441 < __sdf_local_442);
})()) {
{
{
    var __sdf_local_443 = (__sdf_seq_copy_plain((*__sdf_p_57)));
    _ = __sdf_local_443;
    var __sdf_local_444 = (__sdf_local_59);
    _ = __sdf_local_444;
    return __sdf_seq_read(__sdf_local_443, __sdf_local_444);
}
}
} else {
{
{
    var __sdf_local_447 = (__sdf_seq_copy_plain((*__sdf_p_58)));
    _ = __sdf_local_447;
    var __sdf_local_448 = (func() uint64 {
    var __sdf_local_445 = (__sdf_local_59);
    _ = __sdf_local_445;
    var __sdf_local_446 = (__sdf_seq_len((*__sdf_p_57)));
    _ = __sdf_local_446;
    return __sdf_integer_op(__sdf_local_445, __sdf_local_446, '-');
})();
    _ = __sdf_local_448;
    return __sdf_seq_read(__sdf_local_447, __sdf_local_448);
}
}
}
}
});
}
  }
func __sdf_public_fn_130(__sdf_p_60 *[]__sdf_public_type_99, __sdf_p_61 *[]__sdf_public_type_99) []__sdf_public_type_99 {
{
    return __sdf_seq_generate((func() uint64 {
    var __sdf_local_449 = (__sdf_seq_len((*__sdf_p_60)));
    _ = __sdf_local_449;
    var __sdf_local_450 = (__sdf_seq_len((*__sdf_p_61)));
    _ = __sdf_local_450;
    return __sdf_integer_op(__sdf_local_449, __sdf_local_450, '+');
})(), func(__sdf_local_62 uint64) __sdf_public_type_99 {
{
if ((func() bool {
    var __sdf_local_451 = (__sdf_local_62);
    _ = __sdf_local_451;
    var __sdf_local_452 = (__sdf_seq_len((*__sdf_p_60)));
    _ = __sdf_local_452;
    return (__sdf_local_451 < __sdf_local_452);
})()) {
{
{
    var __sdf_local_453 = (__sdf_seq_copy_plain((*__sdf_p_60)));
    _ = __sdf_local_453;
    var __sdf_local_454 = (__sdf_local_62);
    _ = __sdf_local_454;
    return __sdf_seq_read(__sdf_local_453, __sdf_local_454);
}
}
} else {
{
{
    var __sdf_local_457 = (__sdf_seq_copy_plain((*__sdf_p_61)));
    _ = __sdf_local_457;
    var __sdf_local_458 = (func() uint64 {
    var __sdf_local_455 = (__sdf_local_62);
    _ = __sdf_local_455;
    var __sdf_local_456 = (__sdf_seq_len((*__sdf_p_60)));
    _ = __sdf_local_456;
    return __sdf_integer_op(__sdf_local_455, __sdf_local_456, '-');
})();
    _ = __sdf_local_458;
    return __sdf_seq_read(__sdf_local_457, __sdf_local_458);
}
}
}
}
});
}
  }
func __sdf_public_fn_131(__sdf_p_63 []__sdf_public_type_112, __sdf_p_64 __sdf_public_type_105, __sdf_p_65 []string, __sdf_p_66 uint64, __sdf_p_67 uint64) __sdf_outcome[[]__sdf_public_type_99, string] {
    return __sdf_with_return(func(__sdf_return_token *byte) __sdf_outcome[[]__sdf_public_type_99, string] {
    var __sdf_local_68 = (func() uint64 {
    var __sdf_local_459 = (__sdf_p_63);
    _ = __sdf_local_459;
    return __sdf_seq_len(__sdf_local_459);
})();
    _ = __sdf_local_68;
    var __sdf_local_69 = (uint64(18446744073709551615));
    _ = __sdf_local_69;
    _ = (func() struct{} {
    var __sdf_match_21 = __sdf_public_fn_128(((__sdf_p_63)), ((__sdf_local_68)), (__sdf_local_69));
    _ = __sdf_match_21;
switch ((__sdf_match_21).sdf_tag) {
case 2: {
    var __sdf_local_70 = (__sdf_match_21).sdf_failure;
    _ = __sdf_local_70;
{
    panic(__sdf_function_return[__sdf_outcome[[]__sdf_public_type_99, string]]{__sdf_return_token, __sdf_outcome[[]__sdf_public_type_99, string]{sdf_tag: 2, sdf_failure: (__sdf_local_70)}});
}
}
case 1: {
{
    return struct{}{};
}
}
}
panic("invalid match tag");
})();
    var __sdf_local_71 = (func() []__sdf_public_type_105 {
    var __sdf_local_460 = ((__sdf_p_64));
    _ = __sdf_local_460;
    return []__sdf_public_type_105{__sdf_local_460};
})();
    _ = __sdf_local_71;
    var __sdf_local_72 = ([]__sdf_public_type_99{});
    _ = __sdf_local_72;
    var __sdf_local_73 = (uint64(0));
    _ = __sdf_local_73;
    for ((func() bool {
if ((func() bool {
    var __sdf_local_463 = (func() uint64 {
    var __sdf_local_462 = (__sdf_local_71);
    _ = __sdf_local_462;
    return __sdf_seq_len(__sdf_local_462);
})();
    _ = __sdf_local_463;
    var __sdf_local_464 = __sdf_integer_convert[uint64]((int32(0)));
    _ = __sdf_local_464;
    return (__sdf_local_463 > __sdf_local_464);
})()) {
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_465 = (__sdf_local_73);
    _ = __sdf_local_465;
    var __sdf_local_466 = (__sdf_p_66);
    _ = __sdf_local_466;
    return (__sdf_local_465 >= __sdf_local_466);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[[]__sdf_public_type_99, string]]{__sdf_return_token, __sdf_outcome[[]__sdf_public_type_99, string]{sdf_tag: 2, sdf_failure: ("trace-limit")}});
}
} else {
{
    return struct{}{};
}
}
})());
    _ = (func() uint64 {
    var __sdf_local_469 = (func() uint64 {
    var __sdf_local_467 = (__sdf_local_73);
    _ = __sdf_local_467;
    var __sdf_local_468 = (uint64(1));
    _ = __sdf_local_468;
    return __sdf_integer_op(__sdf_local_467, __sdf_local_468, '+');
})();
    _ = __sdf_local_469;
    __sdf_local_73 = __sdf_local_469;
    return __sdf_local_73;
})();
    var __sdf_local_74 = ((func() __sdf_public_type_105 {
    var __sdf_local_470 = (__sdf_local_71);
    _ = __sdf_local_470;
    var __sdf_local_471 = (uint64(0));
    _ = __sdf_local_471;
    return __sdf_seq_read(__sdf_local_470, __sdf_local_471);
})());
    _ = __sdf_local_74;
    var __sdf_local_75 = __sdf_public_fn_126(&__sdf_p_63, &__sdf_local_74, &__sdf_local_68);
    _ = __sdf_local_75;
    _ = (func() struct{} {
    var __sdf_match_225 = (__sdf_local_75);
    _ = __sdf_match_225;
switch ((__sdf_match_225).sdf_tag) {
case 1: {
    var __sdf_local_76 = (__sdf_match_225).sdf_payload;
    _ = __sdf_local_76;
    {
    }
    var __sdf_local_77 = ((func() __sdf_public_type_112 {
    var __sdf_local_472 = (__sdf_p_63);
    _ = __sdf_local_472;
    var __sdf_local_473 = (__sdf_local_76);
    _ = __sdf_local_473;
    return __sdf_seq_read(__sdf_local_472, __sdf_local_473);
})());
    _ = __sdf_local_77;
    _ = ((func() struct{} {
if ((func() bool {
    var __sdf_local_479 = (func() uint64 {
    var __sdf_local_475 = (func() []__sdf_public_type_99 {
    var __sdf_local_474 = (__sdf_local_77);
    _ = __sdf_local_474;
    return __sdf_seq_copy_plain((__sdf_local_474).__sdf_field_115);
})();
    _ = __sdf_local_475;
    return __sdf_seq_len(__sdf_local_475);
})();
    _ = __sdf_local_479;
    var __sdf_local_480 = (func() uint64 {
    var __sdf_local_477 = (__sdf_p_67);
    _ = __sdf_local_477;
    var __sdf_local_478 = (func() uint64 {
    var __sdf_local_476 = (__sdf_local_72);
    _ = __sdf_local_476;
    return __sdf_seq_len(__sdf_local_476);
})();
    _ = __sdf_local_478;
    return __sdf_integer_op(__sdf_local_477, __sdf_local_478, '-');
})();
    _ = __sdf_local_480;
    return (__sdf_local_479 > __sdf_local_480);
})()) {
{
    panic(__sdf_function_return[__sdf_outcome[[]__sdf_public_type_99, string]]{__sdf_return_token, __sdf_outcome[[]__sdf_public_type_99, string]{sdf_tag: 2, sdf_failure: ("origin-limit")}});
}
} else {
{
    return struct{}{};
}
}
})());
    _ = (func() []__sdf_public_type_99 {
    var __sdf_local_481 = __sdf_public_fn_130(&__sdf_local_72, __sdf_borrow_temporary((__sdf_local_77).__sdf_field_115));
    _ = __sdf_local_481;
    __sdf_local_72 = __sdf_local_481;
    return __sdf_local_72;
})();
    var __sdf_local_78 = ([]__sdf_public_type_105{});
    _ = __sdf_local_78;
    for _, __sdf_each_79 := range (func() []__sdf_public_type_109 {
    var __sdf_local_482 = (__sdf_local_77);
    _ = __sdf_local_482;
    return __sdf_seq_copy_plain((__sdf_local_482).__sdf_field_116);
})() {
    var __sdf_local_79 = __sdf_each_79;
    _ = __sdf_local_79;
    _ = ((func() struct{} {
if (__sdf_public_fn_127(&__sdf_p_65, __sdf_borrow_temporary((__sdf_local_79).__sdf_field_110))) {
    _ = (func() []__sdf_public_type_105 {
    var __sdf_local_486 = (func() []__sdf_public_type_105 {
    var __sdf_arg_378_1 = (func() []__sdf_public_type_105 {
    var __sdf_local_485 = (func() __sdf_public_type_105 {
    var __sdf_local_484 = (__sdf_local_79);
    _ = __sdf_local_484;
    return (__sdf_local_484).__sdf_field_111;
})();
    _ = __sdf_local_485;
    return []__sdf_public_type_105{__sdf_local_485};
})();
    _ = __sdf_arg_378_1;
    return __sdf_public_fn_129(&__sdf_local_78, __sdf_borrow_temporary(__sdf_arg_378_1));
})();
    _ = __sdf_local_486;
    __sdf_local_78 = __sdf_local_486;
    return __sdf_local_78;
})();
{
    return struct{}{};
}
} else {
{
    return struct{}{};
}
}
})());
    }
    var __sdf_local_81 = (__sdf_seq_generate((func() uint64 {
    var __sdf_local_488 = (func() uint64 {
    var __sdf_local_487 = (__sdf_local_71);
    _ = __sdf_local_487;
    return __sdf_seq_len(__sdf_local_487);
})();
    _ = __sdf_local_488;
    var __sdf_local_489 = (uint64(1));
    _ = __sdf_local_489;
    return __sdf_integer_op(__sdf_local_488, __sdf_local_489, '-');
})(), func(__sdf_local_80 uint64) __sdf_public_type_105 {
{
    var __sdf_local_492 = (__sdf_local_71);
    _ = __sdf_local_492;
    var __sdf_local_493 = (func() uint64 {
    var __sdf_local_490 = (__sdf_local_80);
    _ = __sdf_local_490;
    var __sdf_local_491 = (uint64(1));
    _ = __sdf_local_491;
    return __sdf_integer_op(__sdf_local_490, __sdf_local_491, '+');
})();
    _ = __sdf_local_493;
    return __sdf_seq_read(__sdf_local_492, __sdf_local_493);
}
}));
    _ = __sdf_local_81;
    _ = (func() []__sdf_public_type_105 {
    var __sdf_local_494 = __sdf_public_fn_129(&__sdf_local_78, &__sdf_local_81);
    _ = __sdf_local_494;
    __sdf_local_71 = __sdf_local_494;
    return __sdf_local_71;
})();
{
    return struct{}{};
}
}
case 0: {
    {
{
    panic(__sdf_function_return[__sdf_outcome[[]__sdf_public_type_99, string]]{__sdf_return_token, __sdf_outcome[[]__sdf_public_type_99, string]{sdf_tag: 2, sdf_failure: ("unknown-element")}});
}
    }
}
}
panic("invalid match tag");
})();
{
    return true;
}
} else {
{
    return false;
}
}
})()) {
    }
{
    return __sdf_outcome[[]__sdf_public_type_99, string]{sdf_tag: 1, sdf_success: (__sdf_local_72)};
}
    });
  }
func __sdf_public_fn_132(__sdf_p_82 []__sdf_public_type_112, __sdf_p_83 __sdf_public_type_105, __sdf_p_84 uint64, __sdf_p_85 uint64) __sdf_outcome[[]__sdf_public_type_99, string] {
    var __sdf_local_86 = (func() []string {
    var __sdf_local_495 = ("emitted_from");
    _ = __sdf_local_495;
    var __sdf_local_496 = ("derived_from");
    _ = __sdf_local_496;
    return []string{__sdf_local_495, __sdf_local_496};
})();
    _ = __sdf_local_86;
    return __sdf_public_fn_131((__sdf_p_82), (__sdf_p_83), (__sdf_local_86), (__sdf_p_84), (__sdf_p_85));
  }
func __sdf_public_fn_133(__sdf_p_87 []__sdf_public_type_112, __sdf_p_88 __sdf_public_type_105, __sdf_p_89 uint64, __sdf_p_90 uint64) __sdf_outcome[[]__sdf_public_type_99, string] {
    var __sdf_local_91 = (func() []string {
    var __sdf_local_497 = ("emitted_from");
    _ = __sdf_local_497;
    var __sdf_local_498 = ("constructed_at");
    _ = __sdf_local_498;
    var __sdf_local_499 = ("transformed_by");
    _ = __sdf_local_499;
    return []string{__sdf_local_497, __sdf_local_498, __sdf_local_499};
})();
    _ = __sdf_local_91;
    return __sdf_public_fn_131((__sdf_p_87), (__sdf_p_88), (__sdf_local_91), (__sdf_p_89), (__sdf_p_90));
  }
