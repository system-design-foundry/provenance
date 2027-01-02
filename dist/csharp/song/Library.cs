using __SdfPublicRuntime = global::@provenance_runtime;
namespace @provenance;
internal readonly record struct SdfUnitValue;
public readonly struct __SdfMaybe<T> {
    internal byte sdf_tag { get; init; }
    internal T sdf_payload { get; init; }
}
public readonly struct __SdfOutcome<T, E> {
    internal byte sdf_tag { get; init; }
    internal T sdf_success { get; init; }
    internal E sdf_failure { get; init; }
}
internal readonly struct @__sdf_public_type_92 {
  internal ulong @__sdf_field_93 { get; init; }
  internal ulong @__sdf_field_94 { get; init; }
  internal ulong @__sdf_field_95 { get; init; }
}
internal readonly struct @__sdf_public_type_96 {
  internal @__sdf_public_type_92 @__sdf_field_97 { get; init; }
  internal @__sdf_public_type_92 @__sdf_field_98 { get; init; }
}
internal readonly struct @__sdf_public_type_99 {
  internal string @__sdf_field_100 { get; init; }
  internal ulong @__sdf_field_101 { get; init; }
  internal ulong @__sdf_field_102 { get; init; }
  internal __SdfMaybe<@__sdf_public_type_96> @__sdf_field_103 { get; init; }
  internal byte[] @__sdf_field_104 { get; init; }
}
internal readonly struct @__sdf_public_type_105 {
  internal string @__sdf_field_106 { get; init; }
  internal string @__sdf_field_107 { get; init; }
  internal string @__sdf_field_108 { get; init; }
}
internal readonly struct @__sdf_public_type_109 {
  internal string @__sdf_field_110 { get; init; }
  internal @__sdf_public_type_105 @__sdf_field_111 { get; init; }
}
internal readonly struct @__sdf_public_type_112 {
  internal @__sdf_public_type_105 @__sdf_field_113 { get; init; }
  internal string @__sdf_field_114 { get; init; }
  internal @__sdf_public_type_99[] @__sdf_field_115 { get; init; }
  internal @__sdf_public_type_109[] @__sdf_field_116 { get; init; }
}
public static partial class Api {
  private static void SdfValidateString(string value) {
    if (value is null) throw new global::System.ArgumentNullException(nameof(value));
    for (int i = 0; i < value.Length; i++) {
      if (!char.IsSurrogate(value[i])) continue;
      if (!char.IsHighSurrogate(value[i]) || ++i == value.Length || !char.IsLowSurrogate(value[i]))
        throw new global::System.ArgumentException("Invalid UTF-16", nameof(value));
    }
  }
  private static bool SdfLoopCondition(bool value) => value;
  private static int __sdf_shift_count(uint count, uint width) => count < width
      ? (int)count : throw new global::System.OverflowException("integer shift out of range");
  private static global::System.Numerics.BigInteger SdfIntegerOp(global::System.Numerics.BigInteger left,
      global::System.Numerics.BigInteger right, char operation, global::System.Numerics.BigInteger minimum) {
    if ((operation == '/' || operation == '%') && left == minimum && right == -1)
      throw new global::System.OverflowException();
    return operation switch {
      '+' => left + right,
      '-' => left - right,
      '*' => left * right,
      '/' => left / right,
      _ => left % right
    };
  }

private static float __sdf_f32(float value) => float.IsNaN(value)
    ? global::System.BitConverter.Int32BitsToSingle(0x7fc00000) : value;
private static double __sdf_f64(double value) => double.IsNaN(value)
    ? global::System.BitConverter.Int64BitsToDouble(0x7ff8000000000000) : value;
private static bool __sdf_float_nan(double value) => double.IsNaN(value);
private static bool __sdf_float_infinite(double value) => double.IsInfinity(value);
private static bool __sdf_float_finite(double value) => double.IsFinite(value);
private static bool __sdf_float_negative(double value) =>
    !double.IsNaN(value) && global::System.BitConverter.DoubleToInt64Bits(value) < 0;
private static double __sdf_float_to_integer(double value, double lower, double upper) {
    double truncated = global::System.Math.Truncate(value);
    if (!(truncated >= lower && truncated < upper))
        throw new global::System.OverflowException("floating conversion out of range");
    return truncated;
}
private static double __sdf_integer_float(global::System.Numerics.BigInteger value, int precision) {
    var magnitude = global::System.Numerics.BigInteger.Abs(value);
    int shift = global::System.Math.Max(0, (int)magnitude.GetBitLength() - precision);
    var significant = magnitude >> shift;
    if (shift > 0) {
        var discarded = magnitude - (significant << shift);
        var half = global::System.Numerics.BigInteger.One << (shift - 1);
        if (discarded > half || (discarded == half && !significant.IsEven)) significant++;
    }
    double rounded = global::System.Math.ScaleB((double)significant, shift);
    return value.Sign < 0 ? -rounded : rounded;
}

  private static ulong SdfBytes_len(byte[] value) => (ulong)value.LongLength;
  private static byte SdfBytes_read(byte[] value, ulong index) {
    if (index >= (ulong)value.LongLength) throw new global::System.IndexOutOfRangeException();
    return value[(int)index];
  }
  private static byte[] SdfBytes_copy(byte[] value) {
    global::System.ArgumentNullException.ThrowIfNull(value);
    return (byte[])value.Clone();
  }
  private static byte[] SdfBytes_slice(byte[] value, ulong offset, ulong length) {
    ulong size = (ulong)value.LongLength;
    if (offset > size || length > size - offset) throw new global::System.IndexOutOfRangeException();
    var result = new byte[(int)length];
    global::System.Array.Copy(value, (int)offset, result, 0, (int)length);
    return result;
  }
  private static byte[] SdfBytes_concat(byte[] left, byte[] right) {
    var result = new byte[checked(left.Length + right.Length)];
    global::System.Array.Copy(left, 0, result, 0, left.Length);
    global::System.Array.Copy(right, 0, result, left.Length, right.Length);
    return result;
  }
  private static bool SdfBytes_equal(byte[] left, byte[] right) {
    if (left.Length != right.Length) return false;
    for (int i = 0; i < left.Length; i++) if (left[i] != right[i]) return false;
    return true;
  }
  private static global::System.ArraySegment<byte> SdfBytes_allocate(ulong length) {
    if (length > __SdfMaxAllocationBytes || length > (ulong)global::System.Array.MaxLength)
      throw new global::System.ArgumentOutOfRangeException(nameof(length));
    return new global::System.ArraySegment<byte>(new byte[(int)length]);
  }
  private static ulong SdfBytes_buffer_len(global::System.ArraySegment<byte> value) => (ulong)value.Count;
  private static byte SdfBytes_buffer_read(ulong index, global::System.ArraySegment<byte> value) {
    if (index >= (ulong)value.Count) throw new global::System.IndexOutOfRangeException();
    return value[(int)index];
  }
  private static void SdfBytes_buffer_write(global::System.ArraySegment<byte> value, ulong index, byte item) {
    if (index >= (ulong)value.Count) throw new global::System.IndexOutOfRangeException();
    value[(int)index] = item;
  }
  private static global::System.ArraySegment<byte> SdfBytes_buffer_slice(
      global::System.ArraySegment<byte> value, ulong offset, ulong length) {
    ulong size = (ulong)value.Count;
    if (offset > size || length > size - offset) throw new global::System.IndexOutOfRangeException();
    return value.Slice((int)offset, (int)length);
  }
  private static byte[] SdfBytes_concat_buffer(byte[] left, global::System.ArraySegment<byte> right) {
    var result = new byte[checked(left.Length + right.Count)];
    global::System.Array.Copy(left, result, left.Length);
    if (right.Count != 0) global::System.Array.Copy(right.Array!, right.Offset, result, left.Length, right.Count);
    return result;
  }

  private static __SdfMaybe<T> SdfMaybe_copy<T>(__SdfMaybe<T> option, global::System.Func<T,T> copy) =>
    option.sdf_tag == 0 ? default : new __SdfMaybe<T>{sdf_tag = 1, sdf_payload = copy(option.sdf_payload)};
  private static bool SdfMaybe_equal<T>(__SdfMaybe<T> left, __SdfMaybe<T> right, global::System.Func<T,T,bool> same) =>
    left.sdf_tag == right.sdf_tag && (left.sdf_tag == 0 || same(left.sdf_payload, right.sdf_payload));
  public sealed class __SdfValueSlot<T> {
    private readonly global::System.Func<T> read;
    private readonly global::System.Action<T> write;
    public __SdfValueSlot(global::System.Func<T> read, global::System.Action<T> write) {
      this.read = read;
      this.write = write;
    }
    public T Value { get => read(); set => write(value); }
  }
  private static __SdfOutcome<T,E> SdfOutcome_copy<T,E>(__SdfOutcome<T,E> value,
      global::System.Func<T,T> good, global::System.Func<E,E> bad) => value.sdf_tag switch {
    1 => new __SdfOutcome<T,E>{sdf_tag = 1, sdf_success = good(value.sdf_success)},
    2 => new __SdfOutcome<T,E>{sdf_tag = 2, sdf_failure = bad(value.sdf_failure)},
    _ => throw new global::System.InvalidOperationException("invalid outcome tag")
  };
  private static bool SdfOutcome_equal<T,E>(__SdfOutcome<T,E> a, __SdfOutcome<T,E> b,
      global::System.Func<T,T,bool> good, global::System.Func<E,E,bool> bad) =>
    a.sdf_tag == b.sdf_tag && (a.sdf_tag == 1 ? good(a.sdf_success, b.sdf_success) :
      a.sdf_tag == 2 && bad(a.sdf_failure, b.sdf_failure));
  private abstract class __SdfControlTransfer : global::System.Exception {}
  private sealed class __SdfFunctionReturn<T> : __SdfControlTransfer {
    internal readonly object Token;
    internal readonly T Value;
    internal __SdfFunctionReturn(object token, T value) { Token = token; Value = value; }
  }
  private sealed class __SdfLoopTransfer : __SdfControlTransfer {
    internal readonly object Token;
    internal readonly bool Continuing;
    internal __SdfLoopTransfer(object token, bool continuing) { Token = token; Continuing = continuing; }
  }

  private const ulong __SdfMaxSequenceElements = 18446744073709551615UL;
  private const ulong __SdfMaxAllocationBytes = 18446744073709551615UL;
  private static ulong SdfSeq_len<T>(T[] items) => (ulong)items.LongLength;
  private static T SdfSeq_read<T>(T[] items, ulong index) {
    if (index >= (ulong)items.LongLength) throw new global::System.IndexOutOfRangeException();
    return items[(int)index];
  }
  private static __SdfMaybe<T> SdfSeq_optional<T>(T[] items, ulong index) =>
    index < (ulong)items.LongLength ? new __SdfMaybe<T>{sdf_tag = 1, sdf_payload = items[(int)index]} : default;
  private static T SdfSeq_or_else<T>(T[] items, ulong index, global::System.Func<T> otherwise) =>
    index < (ulong)items.LongLength ? items[(int)index] : otherwise();
  private static T[] SdfSeq_generate<T>(ulong count, global::System.Func<ulong,T> element) {
    if (count > (ulong)global::System.Array.MaxLength || count > __SdfMaxSequenceElements
        || count > __SdfMaxAllocationBytes / (ulong)global::System.IntPtr.Size)
        throw new global::System.OverflowException("sequence length out of range");
    var items = new T[(int)count];
    for (int i = 0; i < items.Length; i++) items[i] = element((ulong)i);
    return items;
  }
  private static T[] SdfSeq_copy<T>(T[] items, global::System.Func<T,T> copy) {
    var result = new T[items.Length];
    for (int i = 0; i < items.Length; i++) result[i] = copy(items[i]);
    return result;
  }
  private static bool SdfSeq_equal<T>(T[] left, T[] right, global::System.Func<T,T,bool> same) {
    if (left.Length != right.Length) return false;
    for (int i = 0; i < left.Length; i++) if (!same(left[i], right[i])) return false;
    return true;
  }
private static __SdfValueSlot<B> __sdf_project_slot<A,B>(__SdfValueSlot<A> slot,
    global::System.Func<A,B> read, global::System.Func<A,B,A> replace) {
    return new(() => read(slot.Value), value => slot.Value = replace(slot.Value, value));
}
private static T[] SdfSeq_replace<T>(T[] values, ulong index, T value) {
    if (index >= (ulong)values.Length) throw new global::System.IndexOutOfRangeException();
    var result = (T[])values.Clone();
    result[(int)index] = value;
    return result;
}

  private static bool @__sdf_nominal_equal_92(@__sdf_public_type_92 @sdf_left, @__sdf_public_type_92 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_92.@__sdf_nominal_equal_92(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_92 {
  public static bool @__sdf_nominal_equal_92(@__sdf_public_type_92 @sdf_left, @__sdf_public_type_92 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_93 == (@sdf_right).@__sdf_field_93) && ((@sdf_left).@__sdf_field_94 == (@sdf_right).@__sdf_field_94) && ((@sdf_left).@__sdf_field_95 == (@sdf_right).@__sdf_field_95);
  }
  }
  private static bool @__sdf_nominal_equal_96(@__sdf_public_type_96 @sdf_left, @__sdf_public_type_96 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_96.@__sdf_nominal_equal_96(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_96 {
  public static bool @__sdf_nominal_equal_96(@__sdf_public_type_96 @sdf_left, @__sdf_public_type_96 @sdf_right) {
    return true && __sdf_nominal_equal_92((@sdf_left).@__sdf_field_97, (@sdf_right).@__sdf_field_97) && __sdf_nominal_equal_92((@sdf_left).@__sdf_field_98, (@sdf_right).@__sdf_field_98);
  }
  }
  private static bool @__sdf_nominal_equal_99(@__sdf_public_type_99 @sdf_left, @__sdf_public_type_99 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_99.@__sdf_nominal_equal_99(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_99 {
  public static bool @__sdf_nominal_equal_99(@__sdf_public_type_99 @sdf_left, @__sdf_public_type_99 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_100 == (@sdf_right).@__sdf_field_100) && ((@sdf_left).@__sdf_field_101 == (@sdf_right).@__sdf_field_101) && ((@sdf_left).@__sdf_field_102 == (@sdf_right).@__sdf_field_102) && SdfMaybe_equal((@sdf_left).@__sdf_field_103, (@sdf_right).@__sdf_field_103, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_96(__sdf_a_0, __sdf_b_0);
}) && SdfBytes_equal((@sdf_left).@__sdf_field_104, (@sdf_right).@__sdf_field_104);
  }
  }
  private static bool @__sdf_nominal_equal_105(@__sdf_public_type_105 @sdf_left, @__sdf_public_type_105 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_105.@__sdf_nominal_equal_105(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_105 {
  public static bool @__sdf_nominal_equal_105(@__sdf_public_type_105 @sdf_left, @__sdf_public_type_105 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_106 == (@sdf_right).@__sdf_field_106) && ((@sdf_left).@__sdf_field_107 == (@sdf_right).@__sdf_field_107) && ((@sdf_left).@__sdf_field_108 == (@sdf_right).@__sdf_field_108);
  }
  }
  private static bool @__sdf_nominal_equal_109(@__sdf_public_type_109 @sdf_left, @__sdf_public_type_109 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_109.@__sdf_nominal_equal_109(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_109 {
  public static bool @__sdf_nominal_equal_109(@__sdf_public_type_109 @sdf_left, @__sdf_public_type_109 @sdf_right) {
    return true && ((@sdf_left).@__sdf_field_110 == (@sdf_right).@__sdf_field_110) && __sdf_nominal_equal_105((@sdf_left).@__sdf_field_111, (@sdf_right).@__sdf_field_111);
  }
  }
  private static bool @__sdf_nominal_equal_112(@__sdf_public_type_112 @sdf_left, @__sdf_public_type_112 @sdf_right) => __SdfFunctionBody___sdf_nominal_equal_112.@__sdf_nominal_equal_112(@sdf_left, @sdf_right);
  private static class __SdfFunctionBody___sdf_nominal_equal_112 {
  public static bool @__sdf_nominal_equal_112(@__sdf_public_type_112 @sdf_left, @__sdf_public_type_112 @sdf_right) {
    return true && __sdf_nominal_equal_105((@sdf_left).@__sdf_field_113, (@sdf_right).@__sdf_field_113) && ((@sdf_left).@__sdf_field_114 == (@sdf_right).@__sdf_field_114) && SdfSeq_equal((@sdf_left).@__sdf_field_115, (@sdf_right).@__sdf_field_115, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_99(__sdf_a_0, __sdf_b_0);
}) && SdfSeq_equal((@sdf_left).@__sdf_field_116, (@sdf_right).@__sdf_field_116, (__sdf_a_0, __sdf_b_0) => {
    return __sdf_nominal_equal_109(__sdf_a_0, __sdf_b_0);
});
  }
  }
  private static __SdfOutcome<@__sdf_public_type_99, string> @__sdf_public_fn_117(string @source, byte[] @input, ulong @start, ulong @end) => __SdfFunctionBody___sdf_public_fn_117.@__sdf_public_fn_117(@source, @input, @start, @end);
  private static class __SdfFunctionBody___sdf_public_fn_117 {
  public static __SdfOutcome<@__sdf_public_type_99, string> @__sdf_public_fn_117(string @source, byte[] @input, ulong @start, ulong @end) {
    SdfValidateString(@source);
    object __sdf_return_token = new object();
    try {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_6 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_134 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @source;
}))();
    _ = @__sdf_local_134;
    var @__sdf_local_135 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_135;
    _ = default(SdfUnitValue);
    return (@__sdf_local_134 == @__sdf_local_135);
}))();
if (__sdf_condition_6) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_99, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-source-id";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_49 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_136 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @start;
}))();
    _ = @__sdf_local_136;
    var @__sdf_local_137 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @end;
}))();
    _ = @__sdf_local_137;
    _ = default(SdfUnitValue);
    return (@__sdf_local_136 > @__sdf_local_137);
}))();
if (__sdf_condition_49) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_99, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-range";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_86 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_138 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @end;
}))();
    _ = @__sdf_local_138;
    var @__sdf_local_139 = SdfBytes_len(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @input;
}))());
    _ = @__sdf_local_139;
    _ = default(SdfUnitValue);
    return (@__sdf_local_138 > @__sdf_local_139);
}))();
if (__sdf_condition_86) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_99, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-range";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
    return ((global::System.Func<__SdfOutcome<@__sdf_public_type_99, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99, string>{sdf_tag = 1, sdf_success = ((global::System.Func<@__sdf_public_type_99>)(() => {
    var @__sdf_local_142 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @source;
}))();
    _ = @__sdf_local_142;
    var @__sdf_local_143 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @start;
}))();
    _ = @__sdf_local_143;
    var @__sdf_local_144 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @end;
}))();
    _ = @__sdf_local_144;
    var @__sdf_local_145 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_96>>)(() => {
    _ = default(SdfUnitValue);
    return default(__SdfMaybe<@__sdf_public_type_96>);
}))();
    _ = @__sdf_local_145;
    var @__sdf_local_146 = SdfBytes_slice(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @input;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @start;
}))(), ((global::System.Func<ulong>)(() => {
    var @__sdf_local_140 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @end;
}))();
    _ = @__sdf_local_140;
    var @__sdf_local_141 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @start;
}))();
    _ = @__sdf_local_141;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_140, @__sdf_local_141, '-', ulong.MinValue));
}))());
    _ = @__sdf_local_146;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_99{@__sdf_field_100 = @__sdf_local_142, @__sdf_field_101 = @__sdf_local_143, @__sdf_field_102 = @__sdf_local_144, @__sdf_field_103 = @__sdf_local_145, @__sdf_field_104 = @__sdf_local_146};
}))()};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99, string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<@__sdf_public_type_92, string> @__sdf_public_fn_118(byte[] @input, ulong @offset) => __SdfFunctionBody___sdf_public_fn_118.@__sdf_public_fn_118(@input, @offset);
  private static class __SdfFunctionBody___sdf_public_fn_118 {
  public static __SdfOutcome<@__sdf_public_type_92, string> @__sdf_public_fn_118(byte[] @input, ulong @offset) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_6 = SdfBytes_len(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @input;
}))());
    _ = @__sdf_local_6;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_13 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_147 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @offset;
}))();
    _ = @__sdf_local_147;
    var @__sdf_local_148 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_6;
}))();
    _ = @__sdf_local_148;
    _ = default(SdfUnitValue);
    return (@__sdf_local_147 > @__sdf_local_148);
}))();
if (__sdf_condition_13) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-range";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    var @__sdf_local_7 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 0UL;
}))();
    _ = @__sdf_local_7;
    var @__sdf_local_8 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_8;
    var @__sdf_local_9 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_9;
    var @__sdf_local_10 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_92>>)(() => {
    _ = default(SdfUnitValue);
    return default(__SdfMaybe<@__sdf_public_type_92>);
}))();
    _ = @__sdf_local_10;
    while (SdfLoopCondition(((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<bool>)(() => {
var __sdf_condition_80 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_150 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_150;
    var @__sdf_local_151 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_6;
}))();
    _ = @__sdf_local_151;
    _ = default(SdfUnitValue);
    return (@__sdf_local_150 < @__sdf_local_151);
}))();
if (__sdf_condition_80) {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_106 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_152 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_152;
    var @__sdf_local_153 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @offset;
}))();
    _ = @__sdf_local_153;
    _ = default(SdfUnitValue);
    return (@__sdf_local_152 == @__sdf_local_153);
}))();
if (__sdf_condition_106) {
    _ = ((global::System.Func<__SdfMaybe<@__sdf_public_type_92>>)(() => {
    var @__sdf_local_157 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_92>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfMaybe<@__sdf_public_type_92>{sdf_tag = 1, sdf_payload = ((global::System.Func<@__sdf_public_type_92>)(() => {
    var @__sdf_local_154 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @offset;
}))();
    _ = @__sdf_local_154;
    var @__sdf_local_155 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_8;
}))();
    _ = @__sdf_local_155;
    var @__sdf_local_156 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_9;
}))();
    _ = @__sdf_local_156;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_92{@__sdf_field_93 = @__sdf_local_154, @__sdf_field_94 = @__sdf_local_155, @__sdf_field_95 = @__sdf_local_156};
}))()};
}))();
    _ = @__sdf_local_157;
    _ = default(SdfUnitValue);
    @__sdf_local_10 = @__sdf_local_157;
    return @__sdf_local_10;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    var @__sdf_local_11 = SdfBytes_read(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @input;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))());
    _ = @__sdf_local_11;
    var @__sdf_local_12 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_12;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_201 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_158 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_158;
    var @__sdf_local_159 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 128;
}))();
    _ = @__sdf_local_159;
    _ = default(SdfUnitValue);
    return (@__sdf_local_158 >= @__sdf_local_159);
}))();
if (__sdf_condition_201) {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_228 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_160 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_160;
    var @__sdf_local_161 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 194;
}))();
    _ = @__sdf_local_161;
    _ = default(SdfUnitValue);
    return (@__sdf_local_160 >= @__sdf_local_161);
}))();
if (__sdf_condition_228) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_254 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_162 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_162;
    var @__sdf_local_163 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 223;
}))();
    _ = @__sdf_local_163;
    _ = default(SdfUnitValue);
    return (@__sdf_local_162 <= @__sdf_local_163);
}))();
if (__sdf_condition_254) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_164 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 2UL;
}))();
    _ = @__sdf_local_164;
    _ = default(SdfUnitValue);
    @__sdf_local_12 = @__sdf_local_164;
    return @__sdf_local_12;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_301 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_165 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_165;
    var @__sdf_local_166 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 224;
}))();
    _ = @__sdf_local_166;
    _ = default(SdfUnitValue);
    return (@__sdf_local_165 >= @__sdf_local_166);
}))();
if (__sdf_condition_301) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_327 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_167 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_167;
    var @__sdf_local_168 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 239;
}))();
    _ = @__sdf_local_168;
    _ = default(SdfUnitValue);
    return (@__sdf_local_167 <= @__sdf_local_168);
}))();
if (__sdf_condition_327) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_169 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 3UL;
}))();
    _ = @__sdf_local_169;
    _ = default(SdfUnitValue);
    @__sdf_local_12 = @__sdf_local_169;
    return @__sdf_local_12;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_374 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_170 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_170;
    var @__sdf_local_171 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 240;
}))();
    _ = @__sdf_local_171;
    _ = default(SdfUnitValue);
    return (@__sdf_local_170 >= @__sdf_local_171);
}))();
if (__sdf_condition_374) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_400 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_172 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_172;
    var @__sdf_local_173 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_173;
    _ = default(SdfUnitValue);
    return (@__sdf_local_172 <= @__sdf_local_173);
}))();
if (__sdf_condition_400) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_174 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 4UL;
}))();
    _ = @__sdf_local_174;
    _ = default(SdfUnitValue);
    @__sdf_local_12 = @__sdf_local_174;
    return @__sdf_local_12;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
}
}))();
}))();
} else {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
}
}))();
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_476 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_175 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_175;
    var @__sdf_local_176 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 240;
}))();
    _ = @__sdf_local_176;
    _ = default(SdfUnitValue);
    return (@__sdf_local_175 >= @__sdf_local_176);
}))();
if (__sdf_condition_476) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_502 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_177 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_177;
    var @__sdf_local_178 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_178;
    _ = default(SdfUnitValue);
    return (@__sdf_local_177 <= @__sdf_local_178);
}))();
if (__sdf_condition_502) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_179 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 4UL;
}))();
    _ = @__sdf_local_179;
    _ = default(SdfUnitValue);
    @__sdf_local_12 = @__sdf_local_179;
    return @__sdf_local_12;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
}
}))();
}))();
} else {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
}
}))();
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_583 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_180 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_180;
    var @__sdf_local_181 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 224;
}))();
    _ = @__sdf_local_181;
    _ = default(SdfUnitValue);
    return (@__sdf_local_180 >= @__sdf_local_181);
}))();
if (__sdf_condition_583) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_609 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_182 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_182;
    var @__sdf_local_183 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 239;
}))();
    _ = @__sdf_local_183;
    _ = default(SdfUnitValue);
    return (@__sdf_local_182 <= @__sdf_local_183);
}))();
if (__sdf_condition_609) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_184 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 3UL;
}))();
    _ = @__sdf_local_184;
    _ = default(SdfUnitValue);
    @__sdf_local_12 = @__sdf_local_184;
    return @__sdf_local_12;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_656 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_185 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_185;
    var @__sdf_local_186 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 240;
}))();
    _ = @__sdf_local_186;
    _ = default(SdfUnitValue);
    return (@__sdf_local_185 >= @__sdf_local_186);
}))();
if (__sdf_condition_656) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_682 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_187 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_187;
    var @__sdf_local_188 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_188;
    _ = default(SdfUnitValue);
    return (@__sdf_local_187 <= @__sdf_local_188);
}))();
if (__sdf_condition_682) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_189 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 4UL;
}))();
    _ = @__sdf_local_189;
    _ = default(SdfUnitValue);
    @__sdf_local_12 = @__sdf_local_189;
    return @__sdf_local_12;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
}
}))();
}))();
} else {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
}
}))();
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_758 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_190 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_190;
    var @__sdf_local_191 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 240;
}))();
    _ = @__sdf_local_191;
    _ = default(SdfUnitValue);
    return (@__sdf_local_190 >= @__sdf_local_191);
}))();
if (__sdf_condition_758) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_784 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_192 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_192;
    var @__sdf_local_193 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_193;
    _ = default(SdfUnitValue);
    return (@__sdf_local_192 <= @__sdf_local_193);
}))();
if (__sdf_condition_784) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_194 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 4UL;
}))();
    _ = @__sdf_local_194;
    _ = default(SdfUnitValue);
    @__sdf_local_12 = @__sdf_local_194;
    return @__sdf_local_12;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
}
}))();
}))();
} else {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
}
}))();
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_875 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_197 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_12;
}))();
    _ = @__sdf_local_197;
    var @__sdf_local_198 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_195 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_6;
}))();
    _ = @__sdf_local_195;
    var @__sdf_local_196 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_196;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_195, @__sdf_local_196, '-', ulong.MinValue));
}))();
    _ = @__sdf_local_198;
    _ = default(SdfUnitValue);
    return (@__sdf_local_197 > @__sdf_local_198);
}))();
if (__sdf_condition_875) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    {
    var @__sdf_local_13 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_13;
    while (SdfLoopCondition(((global::System.Func<bool>)(() => {
    var @__sdf_local_200 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_13;
}))();
    _ = @__sdf_local_200;
    var @__sdf_local_201 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_12;
}))();
    _ = @__sdf_local_201;
    _ = default(SdfUnitValue);
    return (@__sdf_local_200 < @__sdf_local_201);
}))())) {
    var @__sdf_local_14 = SdfBytes_read(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @input;
}))(), ((global::System.Func<ulong>)(() => {
    var @__sdf_local_202 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_202;
    var @__sdf_local_203 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_13;
}))();
    _ = @__sdf_local_203;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_202, @__sdf_local_203, '+', ulong.MinValue));
}))());
    _ = @__sdf_local_14;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_984 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_204 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_204;
    var @__sdf_local_205 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 128;
}))();
    _ = @__sdf_local_205;
    _ = default(SdfUnitValue);
    return (@__sdf_local_204 < @__sdf_local_205);
}))();
if (__sdf_condition_984) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1022 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_206 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_206;
    var @__sdf_local_207 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 191;
}))();
    _ = @__sdf_local_207;
    _ = default(SdfUnitValue);
    return (@__sdf_local_206 > @__sdf_local_207);
}))();
if (__sdf_condition_1022) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1066 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_208 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_13;
}))();
    _ = @__sdf_local_208;
    var @__sdf_local_209 = ((global::System.Func<int, ulong>)(__sdf_value => checked((ulong)__sdf_value)))(((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 1;
}))());
    _ = @__sdf_local_209;
    _ = default(SdfUnitValue);
    return (@__sdf_local_208 == @__sdf_local_209);
}))();
if (__sdf_condition_1066) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1092 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_210 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_210;
    var @__sdf_local_211 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 224;
}))();
    _ = @__sdf_local_211;
    _ = default(SdfUnitValue);
    return (@__sdf_local_210 == @__sdf_local_211);
}))();
if (__sdf_condition_1092) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1118 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_212 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_212;
    var @__sdf_local_213 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 160;
}))();
    _ = @__sdf_local_213;
    _ = default(SdfUnitValue);
    return (@__sdf_local_212 < @__sdf_local_213);
}))();
if (__sdf_condition_1118) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1156 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_214 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_214;
    var @__sdf_local_215 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 237;
}))();
    _ = @__sdf_local_215;
    _ = default(SdfUnitValue);
    return (@__sdf_local_214 == @__sdf_local_215);
}))();
if (__sdf_condition_1156) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1182 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_216 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_216;
    var @__sdf_local_217 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 159;
}))();
    _ = @__sdf_local_217;
    _ = default(SdfUnitValue);
    return (@__sdf_local_216 > @__sdf_local_217);
}))();
if (__sdf_condition_1182) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1220 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_218 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_218;
    var @__sdf_local_219 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 240;
}))();
    _ = @__sdf_local_219;
    _ = default(SdfUnitValue);
    return (@__sdf_local_218 == @__sdf_local_219);
}))();
if (__sdf_condition_1220) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1246 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_220 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_220;
    var @__sdf_local_221 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 144;
}))();
    _ = @__sdf_local_221;
    _ = default(SdfUnitValue);
    return (@__sdf_local_220 < @__sdf_local_221);
}))();
if (__sdf_condition_1246) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1284 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_222 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_222;
    var @__sdf_local_223 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_223;
    _ = default(SdfUnitValue);
    return (@__sdf_local_222 == @__sdf_local_223);
}))();
if (__sdf_condition_1284) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1310 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_224 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_224;
    var @__sdf_local_225 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 143;
}))();
    _ = @__sdf_local_225;
    _ = default(SdfUnitValue);
    return (@__sdf_local_224 > @__sdf_local_225);
}))();
if (__sdf_condition_1310) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1360 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_226 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_226;
    var @__sdf_local_227 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_227;
    _ = default(SdfUnitValue);
    return (@__sdf_local_226 == @__sdf_local_227);
}))();
if (__sdf_condition_1360) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1386 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_228 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_228;
    var @__sdf_local_229 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 143;
}))();
    _ = @__sdf_local_229;
    _ = default(SdfUnitValue);
    return (@__sdf_local_228 > @__sdf_local_229);
}))();
if (__sdf_condition_1386) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1436 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_230 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_230;
    var @__sdf_local_231 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 240;
}))();
    _ = @__sdf_local_231;
    _ = default(SdfUnitValue);
    return (@__sdf_local_230 == @__sdf_local_231);
}))();
if (__sdf_condition_1436) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1462 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_232 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_232;
    var @__sdf_local_233 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 144;
}))();
    _ = @__sdf_local_233;
    _ = default(SdfUnitValue);
    return (@__sdf_local_232 < @__sdf_local_233);
}))();
if (__sdf_condition_1462) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1500 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_234 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_234;
    var @__sdf_local_235 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_235;
    _ = default(SdfUnitValue);
    return (@__sdf_local_234 == @__sdf_local_235);
}))();
if (__sdf_condition_1500) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1526 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_236 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_236;
    var @__sdf_local_237 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 143;
}))();
    _ = @__sdf_local_237;
    _ = default(SdfUnitValue);
    return (@__sdf_local_236 > @__sdf_local_237);
}))();
if (__sdf_condition_1526) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1576 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_238 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_238;
    var @__sdf_local_239 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_239;
    _ = default(SdfUnitValue);
    return (@__sdf_local_238 == @__sdf_local_239);
}))();
if (__sdf_condition_1576) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1602 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_240 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_240;
    var @__sdf_local_241 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 143;
}))();
    _ = @__sdf_local_241;
    _ = default(SdfUnitValue);
    return (@__sdf_local_240 > @__sdf_local_241);
}))();
if (__sdf_condition_1602) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1652 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_242 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_242;
    var @__sdf_local_243 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 237;
}))();
    _ = @__sdf_local_243;
    _ = default(SdfUnitValue);
    return (@__sdf_local_242 == @__sdf_local_243);
}))();
if (__sdf_condition_1652) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1678 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_244 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_244;
    var @__sdf_local_245 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 159;
}))();
    _ = @__sdf_local_245;
    _ = default(SdfUnitValue);
    return (@__sdf_local_244 > @__sdf_local_245);
}))();
if (__sdf_condition_1678) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1716 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_246 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_246;
    var @__sdf_local_247 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 240;
}))();
    _ = @__sdf_local_247;
    _ = default(SdfUnitValue);
    return (@__sdf_local_246 == @__sdf_local_247);
}))();
if (__sdf_condition_1716) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1742 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_248 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_248;
    var @__sdf_local_249 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 144;
}))();
    _ = @__sdf_local_249;
    _ = default(SdfUnitValue);
    return (@__sdf_local_248 < @__sdf_local_249);
}))();
if (__sdf_condition_1742) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1780 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_250 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_250;
    var @__sdf_local_251 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_251;
    _ = default(SdfUnitValue);
    return (@__sdf_local_250 == @__sdf_local_251);
}))();
if (__sdf_condition_1780) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1806 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_252 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_252;
    var @__sdf_local_253 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 143;
}))();
    _ = @__sdf_local_253;
    _ = default(SdfUnitValue);
    return (@__sdf_local_252 > @__sdf_local_253);
}))();
if (__sdf_condition_1806) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1856 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_254 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_254;
    var @__sdf_local_255 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_255;
    _ = default(SdfUnitValue);
    return (@__sdf_local_254 == @__sdf_local_255);
}))();
if (__sdf_condition_1856) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1882 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_256 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_256;
    var @__sdf_local_257 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 143;
}))();
    _ = @__sdf_local_257;
    _ = default(SdfUnitValue);
    return (@__sdf_local_256 > @__sdf_local_257);
}))();
if (__sdf_condition_1882) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1932 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_258 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_258;
    var @__sdf_local_259 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 240;
}))();
    _ = @__sdf_local_259;
    _ = default(SdfUnitValue);
    return (@__sdf_local_258 == @__sdf_local_259);
}))();
if (__sdf_condition_1932) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1958 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_260 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_260;
    var @__sdf_local_261 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 144;
}))();
    _ = @__sdf_local_261;
    _ = default(SdfUnitValue);
    return (@__sdf_local_260 < @__sdf_local_261);
}))();
if (__sdf_condition_1958) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_1996 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_262 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_262;
    var @__sdf_local_263 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_263;
    _ = default(SdfUnitValue);
    return (@__sdf_local_262 == @__sdf_local_263);
}))();
if (__sdf_condition_1996) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_2022 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_264 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_264;
    var @__sdf_local_265 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 143;
}))();
    _ = @__sdf_local_265;
    _ = default(SdfUnitValue);
    return (@__sdf_local_264 > @__sdf_local_265);
}))();
if (__sdf_condition_2022) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_2072 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_266 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_266;
    var @__sdf_local_267 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 244;
}))();
    _ = @__sdf_local_267;
    _ = default(SdfUnitValue);
    return (@__sdf_local_266 == @__sdf_local_267);
}))();
if (__sdf_condition_2072) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_2098 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_268 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_14;
}))());
    _ = @__sdf_local_268;
    var @__sdf_local_269 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 143;
}))();
    _ = @__sdf_local_269;
    _ = default(SdfUnitValue);
    return (@__sdf_local_268 > @__sdf_local_269);
}))();
if (__sdf_condition_2098) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-utf8";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    @__sdf_local_13 = ((ulong)SdfIntegerOp(@__sdf_local_13, 1UL, '+', ulong.MinValue));
    }
    }
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_2154 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_270 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_270;
    var @__sdf_local_271 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 13;
}))();
    _ = @__sdf_local_271;
    _ = default(SdfUnitValue);
    return (@__sdf_local_270 == @__sdf_local_271);
}))();
if (__sdf_condition_2154) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_2180 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_274 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_272 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_272;
    var @__sdf_local_273 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_273;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_272, @__sdf_local_273, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_274;
    var @__sdf_local_275 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_6;
}))();
    _ = @__sdf_local_275;
    _ = default(SdfUnitValue);
    return (@__sdf_local_274 < @__sdf_local_275);
}))();
if (__sdf_condition_2180) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_2219 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_278 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(SdfBytes_read(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @input;
}))(), ((global::System.Func<ulong>)(() => {
    var @__sdf_local_276 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_276;
    var @__sdf_local_277 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_277;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_276, @__sdf_local_277, '+', ulong.MinValue));
}))()));
    _ = @__sdf_local_278;
    var @__sdf_local_279 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 10;
}))();
    _ = @__sdf_local_279;
    _ = default(SdfUnitValue);
    return (@__sdf_local_278 == @__sdf_local_279);
}))();
if (__sdf_condition_2219) {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_2266 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_282 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @offset;
}))();
    _ = @__sdf_local_282;
    var @__sdf_local_283 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_280 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_280;
    var @__sdf_local_281 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_281;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_280, @__sdf_local_281, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_283;
    _ = default(SdfUnitValue);
    return (@__sdf_local_282 == @__sdf_local_283);
}))();
if (__sdf_condition_2266) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "crlf-interior";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_286 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_284 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_284;
    var @__sdf_local_285 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 2UL;
}))();
    _ = @__sdf_local_285;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_284, @__sdf_local_285, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_286;
    _ = default(SdfUnitValue);
    @__sdf_local_7 = @__sdf_local_286;
    return @__sdf_local_7;
}))();
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_289 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_287 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_8;
}))();
    _ = @__sdf_local_287;
    var @__sdf_local_288 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_288;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_287, @__sdf_local_288, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_289;
    _ = default(SdfUnitValue);
    @__sdf_local_8 = @__sdf_local_289;
    return @__sdf_local_8;
}))();
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_290 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_290;
    _ = default(SdfUnitValue);
    @__sdf_local_9 = @__sdf_local_290;
    return @__sdf_local_9;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_293 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_291 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_291;
    var @__sdf_local_292 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_12;
}))();
    _ = @__sdf_local_292;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_291, @__sdf_local_292, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_293;
    _ = default(SdfUnitValue);
    @__sdf_local_7 = @__sdf_local_293;
    return @__sdf_local_7;
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_2427 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_294 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_294;
    var @__sdf_local_295 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 10;
}))();
    _ = @__sdf_local_295;
    _ = default(SdfUnitValue);
    return (@__sdf_local_294 == @__sdf_local_295);
}))();
if (__sdf_condition_2427) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_298 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_296 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_8;
}))();
    _ = @__sdf_local_296;
    var @__sdf_local_297 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_297;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_296, @__sdf_local_297, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_298;
    _ = default(SdfUnitValue);
    @__sdf_local_8 = @__sdf_local_298;
    return @__sdf_local_8;
}))();
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_299 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_299;
    _ = default(SdfUnitValue);
    @__sdf_local_9 = @__sdf_local_299;
    return @__sdf_local_9;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_302 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_300 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_9;
}))();
    _ = @__sdf_local_300;
    var @__sdf_local_301 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_301;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_300, @__sdf_local_301, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_302;
    _ = default(SdfUnitValue);
    @__sdf_local_9 = @__sdf_local_302;
    return @__sdf_local_9;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_305 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_303 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_303;
    var @__sdf_local_304 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_12;
}))();
    _ = @__sdf_local_304;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_303, @__sdf_local_304, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_305;
    _ = default(SdfUnitValue);
    @__sdf_local_7 = @__sdf_local_305;
    return @__sdf_local_7;
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_2569 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_306 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_306;
    var @__sdf_local_307 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 10;
}))();
    _ = @__sdf_local_307;
    _ = default(SdfUnitValue);
    return (@__sdf_local_306 == @__sdf_local_307);
}))();
if (__sdf_condition_2569) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_310 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_308 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_8;
}))();
    _ = @__sdf_local_308;
    var @__sdf_local_309 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_309;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_308, @__sdf_local_309, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_310;
    _ = default(SdfUnitValue);
    @__sdf_local_8 = @__sdf_local_310;
    return @__sdf_local_8;
}))();
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_311 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_311;
    _ = default(SdfUnitValue);
    @__sdf_local_9 = @__sdf_local_311;
    return @__sdf_local_9;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_314 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_312 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_9;
}))();
    _ = @__sdf_local_312;
    var @__sdf_local_313 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_313;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_312, @__sdf_local_313, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_314;
    _ = default(SdfUnitValue);
    @__sdf_local_9 = @__sdf_local_314;
    return @__sdf_local_9;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
} else {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_317 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_315 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_315;
    var @__sdf_local_316 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_12;
}))();
    _ = @__sdf_local_316;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_315, @__sdf_local_316, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_317;
    _ = default(SdfUnitValue);
    @__sdf_local_7 = @__sdf_local_317;
    return @__sdf_local_7;
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_2711 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_318 = ((global::System.Func<byte, int>)(__sdf_value => checked((int)__sdf_value)))(((global::System.Func<byte>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_11;
}))());
    _ = @__sdf_local_318;
    var @__sdf_local_319 = ((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 10;
}))();
    _ = @__sdf_local_319;
    _ = default(SdfUnitValue);
    return (@__sdf_local_318 == @__sdf_local_319);
}))();
if (__sdf_condition_2711) {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_322 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_320 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_8;
}))();
    _ = @__sdf_local_320;
    var @__sdf_local_321 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_321;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_320, @__sdf_local_321, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_322;
    _ = default(SdfUnitValue);
    @__sdf_local_8 = @__sdf_local_322;
    return @__sdf_local_8;
}))();
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_323 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_323;
    _ = default(SdfUnitValue);
    @__sdf_local_9 = @__sdf_local_323;
    return @__sdf_local_9;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_326 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_324 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_9;
}))();
    _ = @__sdf_local_324;
    var @__sdf_local_325 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_325;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_324, @__sdf_local_325, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_326;
    _ = default(SdfUnitValue);
    @__sdf_local_9 = @__sdf_local_326;
    return @__sdf_local_9;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return true;
}))();
} else {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return false;
}))();
}
}))();
}))())) {
    }
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_2836 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_327 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_7;
}))();
    _ = @__sdf_local_327;
    var @__sdf_local_328 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @offset;
}))();
    _ = @__sdf_local_328;
    _ = default(SdfUnitValue);
    return (@__sdf_local_327 == @__sdf_local_328);
}))();
if (__sdf_condition_2836) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 1, sdf_success = ((global::System.Func<@__sdf_public_type_92>)(() => {
    var @__sdf_local_329 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @offset;
}))();
    _ = @__sdf_local_329;
    var @__sdf_local_330 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_8;
}))();
    _ = @__sdf_local_330;
    var @__sdf_local_331 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_9;
}))();
    _ = @__sdf_local_331;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_92{@__sdf_field_93 = @__sdf_local_329, @__sdf_field_94 = @__sdf_local_330, @__sdf_field_95 = @__sdf_local_331};
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    var __sdf_match_2896 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_92>>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_10;
}))();
    _ = __sdf_match_2896;
switch ((__sdf_match_2896).sdf_tag) {
case 1: {
    var @__sdf_local_15 = (__sdf_match_2896).sdf_payload;
    _ = @__sdf_local_15;
    {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 1, sdf_success = ((global::System.Func<@__sdf_public_type_92>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_15;
}))()};
}))());
    }
}
case 0: {
    {
    }
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_92, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_92, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "utf8-boundary";
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    throw new global::System.InvalidOperationException("unreachable transfer");
    } catch (__SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_92, string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<@__sdf_public_type_99, string> @__sdf_public_fn_119(string @source, byte[] @input, ulong @start, ulong @end) => __SdfFunctionBody___sdf_public_fn_119.@__sdf_public_fn_119(@source, @input, @start, @end);
  private static class __SdfFunctionBody___sdf_public_fn_119 {
  public static __SdfOutcome<@__sdf_public_type_99, string> @__sdf_public_fn_119(string @source, byte[] @input, ulong @start, ulong @end) {
    SdfValidateString(@source);
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_22 = ((global::System.Func<@__sdf_public_type_99>)(() => {
    var __sdf_match_2 = @__sdf_public_fn_117(((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @source;
}))(), ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @input;
}))();
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @start;
}))();
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @end;
}))();
}))());
    _ = __sdf_match_2;
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    var @__sdf_local_20 = (__sdf_match_2).sdf_success;
    _ = @__sdf_local_20;
    return ((global::System.Func<@__sdf_public_type_99>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_20;
}))();
}
case 2: {
    var @__sdf_local_21 = (__sdf_match_2).sdf_failure;
    _ = @__sdf_local_21;
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_99, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_21;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_22;
    var @__sdf_local_25 = ((global::System.Func<@__sdf_public_type_92>)(() => {
    var __sdf_match_55 = @__sdf_public_fn_118(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @input;
}))();
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @start;
}))();
}))());
    _ = __sdf_match_55;
switch ((__sdf_match_55).sdf_tag) {
case 1: {
    var @__sdf_local_23 = (__sdf_match_55).sdf_success;
    _ = @__sdf_local_23;
    return ((global::System.Func<@__sdf_public_type_92>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_23;
}))();
}
case 2: {
    var @__sdf_local_24 = (__sdf_match_55).sdf_failure;
    _ = @__sdf_local_24;
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_99, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_24;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_25;
    var @__sdf_local_28 = ((global::System.Func<@__sdf_public_type_92>)(() => {
    var __sdf_match_94 = @__sdf_public_fn_118(((global::System.Func<byte[]>)(() => {
    _ = default(SdfUnitValue);
    return @input;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @end;
}))();
}))());
    _ = __sdf_match_94;
switch ((__sdf_match_94).sdf_tag) {
case 1: {
    var @__sdf_local_26 = (__sdf_match_94).sdf_success;
    _ = @__sdf_local_26;
    return ((global::System.Func<@__sdf_public_type_92>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_26;
}))();
}
case 2: {
    var @__sdf_local_27 = (__sdf_match_94).sdf_failure;
    _ = @__sdf_local_27;
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_99, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_27;
}))()};
}))());
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    _ = @__sdf_local_28;
    return ((global::System.Func<__SdfOutcome<@__sdf_public_type_99, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99, string>{sdf_tag = 1, sdf_success = ((global::System.Func<@__sdf_public_type_99>)(() => {
    var @__sdf_local_336 = ((global::System.Func<string>)(() => {
    var @__sdf_local_332 = ((global::System.Func<@__sdf_public_type_99>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_22;
}))();
    _ = @__sdf_local_332;
    _ = default(SdfUnitValue);
    return (@__sdf_local_332).@__sdf_field_100;
}))();
    _ = @__sdf_local_336;
    var @__sdf_local_337 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @start;
}))();
    _ = @__sdf_local_337;
    var @__sdf_local_338 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @end;
}))();
    _ = @__sdf_local_338;
    var @__sdf_local_339 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_96>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfMaybe<@__sdf_public_type_96>{sdf_tag = 1, sdf_payload = ((global::System.Func<@__sdf_public_type_96>)(() => {
    var @__sdf_local_333 = ((global::System.Func<@__sdf_public_type_92>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_25;
}))();
    _ = @__sdf_local_333;
    var @__sdf_local_334 = ((global::System.Func<@__sdf_public_type_92>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_28;
}))();
    _ = @__sdf_local_334;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_96{@__sdf_field_97 = @__sdf_local_333, @__sdf_field_98 = @__sdf_local_334};
}))()};
}))();
    _ = @__sdf_local_339;
    var @__sdf_local_340 = ((global::System.Func<byte[]>)(() => {
    var @__sdf_local_335 = ((global::System.Func<@__sdf_public_type_99>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_22;
}))();
    _ = @__sdf_local_335;
    _ = default(SdfUnitValue);
    return SdfBytes_copy((@__sdf_local_335).@__sdf_field_104);
}))();
    _ = @__sdf_local_340;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_99{@__sdf_field_100 = @__sdf_local_336, @__sdf_field_101 = @__sdf_local_337, @__sdf_field_102 = @__sdf_local_338, @__sdf_field_103 = @__sdf_local_339, @__sdf_field_104 = @__sdf_local_340};
}))()};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99, string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static @__sdf_public_type_99 @__sdf_public_fn_120(@__sdf_public_type_99 @location) => __SdfFunctionBody___sdf_public_fn_120.@__sdf_public_fn_120(@location);
  private static class __SdfFunctionBody___sdf_public_fn_120 {
  public static @__sdf_public_type_99 @__sdf_public_fn_120(@__sdf_public_type_99 @location) {
    return ((global::System.Func<@__sdf_public_type_99>)(() => {
    var @__sdf_local_346 = ((global::System.Func<string>)(() => {
    var @__sdf_local_341 = ((global::System.Func<@__sdf_public_type_99>)(() => {
    _ = default(SdfUnitValue);
    return @location;
}))();
    _ = @__sdf_local_341;
    _ = default(SdfUnitValue);
    return (@__sdf_local_341).@__sdf_field_100;
}))();
    _ = @__sdf_local_346;
    var @__sdf_local_347 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_342 = ((global::System.Func<@__sdf_public_type_99>)(() => {
    _ = default(SdfUnitValue);
    return @location;
}))();
    _ = @__sdf_local_342;
    _ = default(SdfUnitValue);
    return (@__sdf_local_342).@__sdf_field_101;
}))();
    _ = @__sdf_local_347;
    var @__sdf_local_348 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_343 = ((global::System.Func<@__sdf_public_type_99>)(() => {
    _ = default(SdfUnitValue);
    return @location;
}))();
    _ = @__sdf_local_343;
    _ = default(SdfUnitValue);
    return (@__sdf_local_343).@__sdf_field_102;
}))();
    _ = @__sdf_local_348;
    var @__sdf_local_349 = ((global::System.Func<__SdfMaybe<@__sdf_public_type_96>>)(() => {
    var @__sdf_local_344 = ((global::System.Func<@__sdf_public_type_99>)(() => {
    _ = default(SdfUnitValue);
    return @location;
}))();
    _ = @__sdf_local_344;
    _ = default(SdfUnitValue);
    return SdfMaybe_copy((@__sdf_local_344).@__sdf_field_103, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_349;
    var @__sdf_local_350 = SdfBytes_copy(((global::System.Func<byte[]>)(() => {
    var @__sdf_local_345 = ((global::System.Func<@__sdf_public_type_99>)(() => {
    _ = default(SdfUnitValue);
    return @location;
}))();
    _ = @__sdf_local_345;
    _ = default(SdfUnitValue);
    return SdfBytes_copy((@__sdf_local_345).@__sdf_field_104);
}))());
    _ = @__sdf_local_350;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_99{@__sdf_field_100 = @__sdf_local_346, @__sdf_field_101 = @__sdf_local_347, @__sdf_field_102 = @__sdf_local_348, @__sdf_field_103 = @__sdf_local_349, @__sdf_field_104 = @__sdf_local_350};
}))();
  }
  }
  private static bool @__sdf_public_fn_121(@__sdf_public_type_105 @reference) => __SdfFunctionBody___sdf_public_fn_121.@__sdf_public_fn_121(@reference);
  private static class __SdfFunctionBody___sdf_public_fn_121 {
  public static bool @__sdf_public_fn_121(@__sdf_public_type_105 @reference) {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<bool>)(() => {
var __sdf_condition_5 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_351 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return (@reference).@__sdf_field_106;
}))();
    _ = @__sdf_local_351;
    var @__sdf_local_352 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_352;
    _ = default(SdfUnitValue);
    return (@__sdf_local_351 == @__sdf_local_352);
}))();
if (__sdf_condition_5) {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return true;
}))();
} else {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<bool>)(() => {
var __sdf_condition_37 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_353 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return (@reference).@__sdf_field_107;
}))();
    _ = @__sdf_local_353;
    var @__sdf_local_354 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_354;
    _ = default(SdfUnitValue);
    return (@__sdf_local_353 == @__sdf_local_354);
}))();
if (__sdf_condition_37) {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return true;
}))();
} else {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<bool>)(() => {
var __sdf_condition_69 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_355 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return (@reference).@__sdf_field_108;
}))();
    _ = @__sdf_local_355;
    var @__sdf_local_356 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_356;
    _ = default(SdfUnitValue);
    return (@__sdf_local_355 == @__sdf_local_356);
}))();
if (__sdf_condition_69) {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return true;
}))();
} else {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return false;
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
  }
  }
  private static bool @__sdf_public_fn_122(@__sdf_public_type_105 @left, @__sdf_public_type_105 @right) => __SdfFunctionBody___sdf_public_fn_122.@__sdf_public_fn_122(@left, @right);
  private static class __SdfFunctionBody___sdf_public_fn_122 {
  public static bool @__sdf_public_fn_122(@__sdf_public_type_105 @left, @__sdf_public_type_105 @right) {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<bool>)(() => {
var __sdf_condition_5 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_357 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return (@left).@__sdf_field_106;
}))();
    _ = @__sdf_local_357;
    var @__sdf_local_358 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return (@right).@__sdf_field_106;
}))();
    _ = @__sdf_local_358;
    _ = default(SdfUnitValue);
    return (@__sdf_local_357 == @__sdf_local_358);
}))();
if (__sdf_condition_5) {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<bool>)(() => {
var __sdf_condition_32 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_359 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return (@left).@__sdf_field_107;
}))();
    _ = @__sdf_local_359;
    var @__sdf_local_360 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return (@right).@__sdf_field_107;
}))();
    _ = @__sdf_local_360;
    _ = default(SdfUnitValue);
    return (@__sdf_local_359 == @__sdf_local_360);
}))();
if (__sdf_condition_32) {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<bool>)(() => {
var __sdf_condition_59 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_361 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return (@left).@__sdf_field_108;
}))();
    _ = @__sdf_local_361;
    var @__sdf_local_362 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return (@right).@__sdf_field_108;
}))();
    _ = @__sdf_local_362;
    _ = default(SdfUnitValue);
    return (@__sdf_local_361 == @__sdf_local_362);
}))();
if (__sdf_condition_59) {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return true;
}))();
} else {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return false;
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return false;
}))();
}
}))();
}))();
} else {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return false;
}))();
}
}))();
}))();
  }
  }
  private static __SdfOutcome<@__sdf_public_type_105, string> @__sdf_public_fn_123(string @artifact, string @revision, string @element) => __SdfFunctionBody___sdf_public_fn_123.@__sdf_public_fn_123(@artifact, @revision, @element);
  private static class __SdfFunctionBody___sdf_public_fn_123 {
  public static __SdfOutcome<@__sdf_public_type_105, string> @__sdf_public_fn_123(string @artifact, string @revision, string @element) {
    SdfValidateString(@artifact);
    SdfValidateString(@revision);
    SdfValidateString(@element);
    object __sdf_return_token = new object();
    try {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_6 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_363 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @artifact;
}))();
    _ = @__sdf_local_363;
    var @__sdf_local_364 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_364;
    _ = default(SdfUnitValue);
    return (@__sdf_local_363 == @__sdf_local_364);
}))();
if (__sdf_condition_6) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_105, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_105, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_105, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_43 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_365 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @revision;
}))();
    _ = @__sdf_local_365;
    var @__sdf_local_366 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_366;
    _ = default(SdfUnitValue);
    return (@__sdf_local_365 == @__sdf_local_366);
}))();
if (__sdf_condition_43) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_105, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_105, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_105, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_80 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_367 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @element;
}))();
    _ = @__sdf_local_367;
    var @__sdf_local_368 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_368;
    _ = default(SdfUnitValue);
    return (@__sdf_local_367 == @__sdf_local_368);
}))();
if (__sdf_condition_80) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_105, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_105, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_105, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
    return ((global::System.Func<__SdfOutcome<@__sdf_public_type_105, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_105, string>{sdf_tag = 1, sdf_success = ((global::System.Func<@__sdf_public_type_105>)(() => {
    var @__sdf_local_369 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @artifact;
}))();
    _ = @__sdf_local_369;
    var @__sdf_local_370 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @revision;
}))();
    _ = @__sdf_local_370;
    var @__sdf_local_371 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @element;
}))();
    _ = @__sdf_local_371;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_105{@__sdf_field_106 = @__sdf_local_369, @__sdf_field_107 = @__sdf_local_370, @__sdf_field_108 = @__sdf_local_371};
}))()};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_105, string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<@__sdf_public_type_109, string> @__sdf_public_fn_124(string @role, @__sdf_public_type_105 @parent) => __SdfFunctionBody___sdf_public_fn_124.@__sdf_public_fn_124(@role, @parent);
  private static class __SdfFunctionBody___sdf_public_fn_124 {
  public static __SdfOutcome<@__sdf_public_type_109, string> @__sdf_public_fn_124(string @role, @__sdf_public_type_105 @parent) {
    SdfValidateString(@role);
    object __sdf_return_token = new object();
    try {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_6 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_372 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @role;
}))();
    _ = @__sdf_local_372;
    var @__sdf_local_373 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_373;
    _ = default(SdfUnitValue);
    return (@__sdf_local_372 == @__sdf_local_373);
}))();
if (__sdf_condition_6) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_109, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_109, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_109, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_43 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_375 = ((global::System.Func<string>)(() => {
    var @__sdf_local_374 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return @parent;
}))();
    _ = @__sdf_local_374;
    _ = default(SdfUnitValue);
    return (@__sdf_local_374).@__sdf_field_106;
}))();
    _ = @__sdf_local_375;
    var @__sdf_local_376 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_376;
    _ = default(SdfUnitValue);
    return (@__sdf_local_375 == @__sdf_local_376);
}))();
if (__sdf_condition_43) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_109, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_109, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_109, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_87 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_378 = ((global::System.Func<string>)(() => {
    var @__sdf_local_377 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return @parent;
}))();
    _ = @__sdf_local_377;
    _ = default(SdfUnitValue);
    return (@__sdf_local_377).@__sdf_field_107;
}))();
    _ = @__sdf_local_378;
    var @__sdf_local_379 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_379;
    _ = default(SdfUnitValue);
    return (@__sdf_local_378 == @__sdf_local_379);
}))();
if (__sdf_condition_87) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_109, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_109, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_109, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_131 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_381 = ((global::System.Func<string>)(() => {
    var @__sdf_local_380 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return @parent;
}))();
    _ = @__sdf_local_380;
    _ = default(SdfUnitValue);
    return (@__sdf_local_380).@__sdf_field_108;
}))();
    _ = @__sdf_local_381;
    var @__sdf_local_382 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_382;
    _ = default(SdfUnitValue);
    return (@__sdf_local_381 == @__sdf_local_382);
}))();
if (__sdf_condition_131) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_109, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_109, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_109, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
    return ((global::System.Func<__SdfOutcome<@__sdf_public_type_109, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_109, string>{sdf_tag = 1, sdf_success = ((global::System.Func<@__sdf_public_type_109>)(() => {
    var @__sdf_local_383 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @role;
}))();
    _ = @__sdf_local_383;
    var @__sdf_local_384 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return @parent;
}))();
    _ = @__sdf_local_384;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_109{@__sdf_field_110 = @__sdf_local_383, @__sdf_field_111 = @__sdf_local_384};
}))()};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_109, string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<@__sdf_public_type_112, string> @__sdf_public_fn_125(@__sdf_public_type_105 @element, string @kind, @__sdf_public_type_99[] @locations, @__sdf_public_type_109[] @relations) => __SdfFunctionBody___sdf_public_fn_125.@__sdf_public_fn_125(@element, @kind, @locations, @relations);
  private static class __SdfFunctionBody___sdf_public_fn_125 {
  public static __SdfOutcome<@__sdf_public_type_112, string> @__sdf_public_fn_125(@__sdf_public_type_105 @element, string @kind, @__sdf_public_type_99[] @locations, @__sdf_public_type_109[] @relations) {
    SdfValidateString(@kind);
    object __sdf_return_token = new object();
    try {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_6 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_386 = ((global::System.Func<string>)(() => {
    var @__sdf_local_385 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return @element;
}))();
    _ = @__sdf_local_385;
    _ = default(SdfUnitValue);
    return (@__sdf_local_385).@__sdf_field_106;
}))();
    _ = @__sdf_local_386;
    var @__sdf_local_387 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_387;
    _ = default(SdfUnitValue);
    return (@__sdf_local_386 == @__sdf_local_387);
}))();
if (__sdf_condition_6) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_112, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_112, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_112, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_50 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_389 = ((global::System.Func<string>)(() => {
    var @__sdf_local_388 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return @element;
}))();
    _ = @__sdf_local_388;
    _ = default(SdfUnitValue);
    return (@__sdf_local_388).@__sdf_field_107;
}))();
    _ = @__sdf_local_389;
    var @__sdf_local_390 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_390;
    _ = default(SdfUnitValue);
    return (@__sdf_local_389 == @__sdf_local_390);
}))();
if (__sdf_condition_50) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_112, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_112, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_112, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_94 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_392 = ((global::System.Func<string>)(() => {
    var @__sdf_local_391 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return @element;
}))();
    _ = @__sdf_local_391;
    _ = default(SdfUnitValue);
    return (@__sdf_local_391).@__sdf_field_108;
}))();
    _ = @__sdf_local_392;
    var @__sdf_local_393 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_393;
    _ = default(SdfUnitValue);
    return (@__sdf_local_392 == @__sdf_local_393);
}))();
if (__sdf_condition_94) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_112, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_112, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_112, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_138 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_394 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @kind;
}))();
    _ = @__sdf_local_394;
    var @__sdf_local_395 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_395;
    _ = default(SdfUnitValue);
    return (@__sdf_local_394 == @__sdf_local_395);
}))();
if (__sdf_condition_138) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_112, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_112, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_112, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
}
}))();
}))();
    return ((global::System.Func<__SdfOutcome<@__sdf_public_type_112, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_112, string>{sdf_tag = 1, sdf_success = ((global::System.Func<@__sdf_public_type_112>)(() => {
    var @__sdf_local_396 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return @element;
}))();
    _ = @__sdf_local_396;
    var @__sdf_local_397 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @kind;
}))();
    _ = @__sdf_local_397;
    var @__sdf_local_398 = ((global::System.Func<@__sdf_public_type_99[]>)(() => {
    _ = default(SdfUnitValue);
    return @locations;
}))();
    _ = @__sdf_local_398;
    var @__sdf_local_399 = ((global::System.Func<@__sdf_public_type_109[]>)(() => {
    _ = default(SdfUnitValue);
    return @relations;
}))();
    _ = @__sdf_local_399;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_112{@__sdf_field_113 = @__sdf_local_396, @__sdf_field_114 = @__sdf_local_397, @__sdf_field_115 = @__sdf_local_398, @__sdf_field_116 = @__sdf_local_399};
}))()};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_112, string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfMaybe<ulong> @__sdf_public_fn_126(@__sdf_public_type_112[] @entries, @__sdf_public_type_105 @wanted, ulong @end) => __SdfFunctionBody___sdf_public_fn_126.@__sdf_public_fn_126(@entries, @wanted, @end);
  private static class __SdfFunctionBody___sdf_public_fn_126 {
  public static __SdfMaybe<ulong> @__sdf_public_fn_126(@__sdf_public_type_112[] @entries, @__sdf_public_type_105 @wanted, ulong @end) {
    object __sdf_return_token = new object();
    try {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_6 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_400 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @end;
}))();
    _ = @__sdf_local_400;
    var @__sdf_local_401 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_len(@entries);
}))();
    _ = @__sdf_local_401;
    _ = default(SdfUnitValue);
    return (@__sdf_local_400 > @__sdf_local_401);
}))();
if (__sdf_condition_6) {
    throw new __SdfFunctionReturn<__SdfMaybe<ulong>>(__sdf_return_token, ((global::System.Func<__SdfMaybe<ulong>>)(() => {
    _ = default(SdfUnitValue);
    return default(__SdfMaybe<ulong>);
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    {
    var @__sdf_local_45 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 0UL;
}))();
    _ = @__sdf_local_45;
    while (SdfLoopCondition(((global::System.Func<bool>)(() => {
    var @__sdf_local_403 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_45;
}))();
    _ = @__sdf_local_403;
    var @__sdf_local_404 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @end;
}))();
    _ = @__sdf_local_404;
    _ = default(SdfUnitValue);
    return (@__sdf_local_403 < @__sdf_local_404);
}))())) {
    var @__sdf_local_46 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_105>)(() => {
    var @__sdf_local_407 = ((global::System.Func<@__sdf_public_type_112>)(() => {
    var @__sdf_local_405 = ((global::System.Func<@__sdf_public_type_112[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy(@entries, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_405;
    var @__sdf_local_406 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_45;
}))();
    _ = @__sdf_local_406;
    _ = default(SdfUnitValue);
    return SdfSeq_read(@__sdf_local_405, @__sdf_local_406);
}))();
    _ = @__sdf_local_407;
    _ = default(SdfUnitValue);
    return (@__sdf_local_407).@__sdf_field_113;
}))();
}))();
    _ = @__sdf_local_46;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_102 = ((global::System.Func<bool>)(() => {
    return @__sdf_public_fn_122(@__sdf_local_46, @wanted);
}))();
if (__sdf_condition_102) {
    throw new __SdfFunctionReturn<__SdfMaybe<ulong>>(__sdf_return_token, ((global::System.Func<__SdfMaybe<ulong>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfMaybe<ulong>{sdf_tag = 1, sdf_payload = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_45;
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    @__sdf_local_45 = ((ulong)SdfIntegerOp(@__sdf_local_45, 1UL, '+', ulong.MinValue));
    }
    }
    return ((global::System.Func<__SdfMaybe<ulong>>)(() => {
    _ = default(SdfUnitValue);
    return default(__SdfMaybe<ulong>);
}))();
    } catch (__SdfFunctionReturn<__SdfMaybe<ulong>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static bool @__sdf_public_fn_127(string[] @roles, string @wanted) => __SdfFunctionBody___sdf_public_fn_127.@__sdf_public_fn_127(@roles, @wanted);
  private static class __SdfFunctionBody___sdf_public_fn_127 {
  public static bool @__sdf_public_fn_127(string[] @roles, string @wanted) {
    SdfValidateString(@wanted);
    object __sdf_return_token = new object();
    try {
    foreach (var __sdf_each_49 in ((global::System.Func<string[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy(@roles, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_49 = __sdf_each_49;
    _ = @__sdf_local_49;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_13 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_409 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_49;
}))();
    _ = @__sdf_local_409;
    var @__sdf_local_410 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @wanted;
}))();
    _ = @__sdf_local_410;
    _ = default(SdfUnitValue);
    return (@__sdf_local_409 == @__sdf_local_410);
}))();
if (__sdf_condition_13) {
    throw new __SdfFunctionReturn<bool>(__sdf_return_token, ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return true;
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    }
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return false;
}))();
    } catch (__SdfFunctionReturn<bool> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<bool, string> @__sdf_public_fn_128(@__sdf_public_type_112[] @entries, ulong @maxEntries, ulong @maxLinks) => __SdfFunctionBody___sdf_public_fn_128.@__sdf_public_fn_128(@entries, @maxEntries, @maxLinks);
  private static class __SdfFunctionBody___sdf_public_fn_128 {
  public static __SdfOutcome<bool, string> @__sdf_public_fn_128(@__sdf_public_type_112[] @entries, ulong @maxEntries, ulong @maxLinks) {
    object __sdf_return_token = new object();
    try {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_6 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_412 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_411 = ((global::System.Func<@__sdf_public_type_112[]>)(() => {
    _ = default(SdfUnitValue);
    return @entries;
}))();
    _ = @__sdf_local_411;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_411);
}))();
    _ = @__sdf_local_412;
    var @__sdf_local_413 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @maxEntries;
}))();
    _ = @__sdf_local_413;
    _ = default(SdfUnitValue);
    return (@__sdf_local_412 > @__sdf_local_413);
}))();
if (__sdf_condition_6) {
    throw new __SdfFunctionReturn<__SdfOutcome<bool, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<bool, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<bool, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "entry-limit";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    var @__sdf_local_53 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 0UL;
}))();
    _ = @__sdf_local_53;
    {
    var @__sdf_local_54 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 0UL;
}))();
    _ = @__sdf_local_54;
    while (SdfLoopCondition(((global::System.Func<bool>)(() => {
    var @__sdf_local_416 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_54;
}))();
    _ = @__sdf_local_416;
    var @__sdf_local_417 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_415 = ((global::System.Func<@__sdf_public_type_112[]>)(() => {
    _ = default(SdfUnitValue);
    return @entries;
}))();
    _ = @__sdf_local_415;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_415);
}))();
    _ = @__sdf_local_417;
    _ = default(SdfUnitValue);
    return (@__sdf_local_416 < @__sdf_local_417);
}))())) {
    var @__sdf_local_55 = ((global::System.Func<@__sdf_public_type_112>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_112>)(() => {
    var @__sdf_local_418 = ((global::System.Func<@__sdf_public_type_112[]>)(() => {
    _ = default(SdfUnitValue);
    return @entries;
}))();
    _ = @__sdf_local_418;
    var @__sdf_local_419 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_54;
}))();
    _ = @__sdf_local_419;
    _ = default(SdfUnitValue);
    return SdfSeq_read(@__sdf_local_418, @__sdf_local_419);
}))();
}))();
    _ = @__sdf_local_55;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_119 = ((global::System.Func<bool>)(() => {
    return @__sdf_public_fn_121((@__sdf_local_55).@__sdf_field_113);
}))();
if (__sdf_condition_119) {
    throw new __SdfFunctionReturn<__SdfOutcome<bool, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<bool, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<bool, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_138 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_421 = ((global::System.Func<string>)(() => {
    var @__sdf_local_420 = ((global::System.Func<@__sdf_public_type_112>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_420;
    _ = default(SdfUnitValue);
    return (@__sdf_local_420).@__sdf_field_114;
}))();
    _ = @__sdf_local_421;
    var @__sdf_local_422 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_422;
    _ = default(SdfUnitValue);
    return (@__sdf_local_421 == @__sdf_local_422);
}))();
if (__sdf_condition_138) {
    throw new __SdfFunctionReturn<__SdfOutcome<bool, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<bool, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<bool, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-identity";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
}
}))();
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_188 = ((global::System.Func<bool>)(() => {
    var __sdf_match_189 = ((global::System.Func<__SdfMaybe<ulong>>)(() => {
    return @__sdf_public_fn_126(@entries, (@__sdf_local_55).@__sdf_field_113, @__sdf_local_54);
}))();
    _ = __sdf_match_189;
switch ((__sdf_match_189).sdf_tag) {
case 1: {
    return true;
}
case 0: {
    return false;
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
if (__sdf_condition_188) {
    throw new __SdfFunctionReturn<__SdfOutcome<bool, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<bool, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<bool, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "duplicate-element";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_218 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_427 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_424 = ((global::System.Func<@__sdf_public_type_109[]>)(() => {
    var @__sdf_local_423 = ((global::System.Func<@__sdf_public_type_112>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_423;
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@__sdf_local_423).@__sdf_field_116, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_424;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_424);
}))();
    _ = @__sdf_local_427;
    var @__sdf_local_428 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_425 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @maxLinks;
}))();
    _ = @__sdf_local_425;
    var @__sdf_local_426 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_53;
}))();
    _ = @__sdf_local_426;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_425, @__sdf_local_426, '-', ulong.MinValue));
}))();
    _ = @__sdf_local_428;
    _ = default(SdfUnitValue);
    return (@__sdf_local_427 > @__sdf_local_428);
}))();
if (__sdf_condition_218) {
    throw new __SdfFunctionReturn<__SdfOutcome<bool, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<bool, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<bool, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "link-limit";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_433 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_431 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_53;
}))();
    _ = @__sdf_local_431;
    var @__sdf_local_432 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_430 = ((global::System.Func<@__sdf_public_type_109[]>)(() => {
    var @__sdf_local_429 = ((global::System.Func<@__sdf_public_type_112>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_429;
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@__sdf_local_429).@__sdf_field_116, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_430;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_430);
}))();
    _ = @__sdf_local_432;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_431, @__sdf_local_432, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_433;
    _ = default(SdfUnitValue);
    @__sdf_local_53 = @__sdf_local_433;
    return @__sdf_local_53;
}))();
    foreach (var __sdf_each_56 in ((global::System.Func<@__sdf_public_type_109[]>)(() => {
    var @__sdf_local_434 = ((global::System.Func<@__sdf_public_type_112>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_55;
}))();
    _ = @__sdf_local_434;
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@__sdf_local_434).@__sdf_field_116, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_56 = __sdf_each_56;
    _ = @__sdf_local_56;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_345 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_437 = ((global::System.Func<string>)(() => {
    var @__sdf_local_436 = ((global::System.Func<@__sdf_public_type_109>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_56;
}))();
    _ = @__sdf_local_436;
    _ = default(SdfUnitValue);
    return (@__sdf_local_436).@__sdf_field_110;
}))();
    _ = @__sdf_local_437;
    var @__sdf_local_438 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "";
}))();
    _ = @__sdf_local_438;
    _ = default(SdfUnitValue);
    return (@__sdf_local_437 == @__sdf_local_438);
}))();
if (__sdf_condition_345) {
    throw new __SdfFunctionReturn<__SdfOutcome<bool, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<bool, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<bool, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "invalid-role";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_395 = ((global::System.Func<bool>)(() => {
    var __sdf_match_396 = ((global::System.Func<__SdfMaybe<ulong>>)(() => {
    return @__sdf_public_fn_126(@entries, (@__sdf_local_56).@__sdf_field_111, @__sdf_local_54);
}))();
    _ = __sdf_match_396;
switch ((__sdf_match_396).sdf_tag) {
case 1: {
    return true;
}
case 0: {
    return false;
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
if (__sdf_condition_395) {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    throw new __SdfFunctionReturn<__SdfOutcome<bool, string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<bool, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<bool, string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "parent-not-earlier";
}))()};
}))());
}
}))();
}))();
    }
    @__sdf_local_54 = ((ulong)SdfIntegerOp(@__sdf_local_54, 1UL, '+', ulong.MinValue));
    }
    }
    return ((global::System.Func<__SdfOutcome<bool, string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<bool, string>{sdf_tag = 1, sdf_success = ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return true;
}))()};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<bool, string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static @__sdf_public_type_105[] @__sdf_public_fn_129(@__sdf_public_type_105[] @left, @__sdf_public_type_105[] @right) => __SdfFunctionBody___sdf_public_fn_129.@__sdf_public_fn_129(@left, @right);
  private static class __SdfFunctionBody___sdf_public_fn_129 {
  public static @__sdf_public_type_105[] @__sdf_public_fn_129(@__sdf_public_type_105[] @left, @__sdf_public_type_105[] @right) {
    return ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_generate(((global::System.Func<ulong>)(() => {
    var @__sdf_local_439 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_len(@left);
}))();
    _ = @__sdf_local_439;
    var @__sdf_local_440 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_len(@right);
}))();
    _ = @__sdf_local_440;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_439, @__sdf_local_440, '+', ulong.MinValue));
}))(), (@__sdf_local_59) => {
    return ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_105>)(() => {
var __sdf_condition_32 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_441 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_59;
}))();
    _ = @__sdf_local_441;
    var @__sdf_local_442 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_len(@left);
}))();
    _ = @__sdf_local_442;
    _ = default(SdfUnitValue);
    return (@__sdf_local_441 < @__sdf_local_442);
}))();
if (__sdf_condition_32) {
    return ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_105>)(() => {
    var @__sdf_local_443 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy(@left, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_443;
    var @__sdf_local_444 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_59;
}))();
    _ = @__sdf_local_444;
    _ = default(SdfUnitValue);
    return SdfSeq_read(@__sdf_local_443, @__sdf_local_444);
}))();
}))();
} else {
    return ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_105>)(() => {
    var @__sdf_local_447 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy(@right, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_447;
    var @__sdf_local_448 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_445 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_59;
}))();
    _ = @__sdf_local_445;
    var @__sdf_local_446 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_len(@left);
}))();
    _ = @__sdf_local_446;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_445, @__sdf_local_446, '-', ulong.MinValue));
}))();
    _ = @__sdf_local_448;
    _ = default(SdfUnitValue);
    return SdfSeq_read(@__sdf_local_447, @__sdf_local_448);
}))();
}))();
}
}))();
}))();
});
}))();
  }
  }
  private static @__sdf_public_type_99[] @__sdf_public_fn_130(@__sdf_public_type_99[] @left, @__sdf_public_type_99[] @right) => __SdfFunctionBody___sdf_public_fn_130.@__sdf_public_fn_130(@left, @right);
  private static class __SdfFunctionBody___sdf_public_fn_130 {
  public static @__sdf_public_type_99[] @__sdf_public_fn_130(@__sdf_public_type_99[] @left, @__sdf_public_type_99[] @right) {
    return ((global::System.Func<@__sdf_public_type_99[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_generate(((global::System.Func<ulong>)(() => {
    var @__sdf_local_449 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_len(@left);
}))();
    _ = @__sdf_local_449;
    var @__sdf_local_450 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_len(@right);
}))();
    _ = @__sdf_local_450;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_449, @__sdf_local_450, '+', ulong.MinValue));
}))(), (@__sdf_local_62) => {
    return ((global::System.Func<@__sdf_public_type_99>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_99>)(() => {
var __sdf_condition_32 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_451 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_62;
}))();
    _ = @__sdf_local_451;
    var @__sdf_local_452 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_len(@left);
}))();
    _ = @__sdf_local_452;
    _ = default(SdfUnitValue);
    return (@__sdf_local_451 < @__sdf_local_452);
}))();
if (__sdf_condition_32) {
    return ((global::System.Func<@__sdf_public_type_99>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_99>)(() => {
    var @__sdf_local_453 = ((global::System.Func<@__sdf_public_type_99[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy(@left, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_453;
    var @__sdf_local_454 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_62;
}))();
    _ = @__sdf_local_454;
    _ = default(SdfUnitValue);
    return SdfSeq_read(@__sdf_local_453, @__sdf_local_454);
}))();
}))();
} else {
    return ((global::System.Func<@__sdf_public_type_99>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_99>)(() => {
    var @__sdf_local_457 = ((global::System.Func<@__sdf_public_type_99[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_copy(@right, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_457;
    var @__sdf_local_458 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_455 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_62;
}))();
    _ = @__sdf_local_455;
    var @__sdf_local_456 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_len(@left);
}))();
    _ = @__sdf_local_456;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_455, @__sdf_local_456, '-', ulong.MinValue));
}))();
    _ = @__sdf_local_458;
    _ = default(SdfUnitValue);
    return SdfSeq_read(@__sdf_local_457, @__sdf_local_458);
}))();
}))();
}
}))();
}))();
});
}))();
  }
  }
  private static __SdfOutcome<@__sdf_public_type_99[], string> @__sdf_public_fn_131(@__sdf_public_type_112[] @entries, @__sdf_public_type_105 @wanted, string[] @roles, ulong @maxSteps, ulong @maxOrigins) => __SdfFunctionBody___sdf_public_fn_131.@__sdf_public_fn_131(@entries, @wanted, @roles, @maxSteps, @maxOrigins);
  private static class __SdfFunctionBody___sdf_public_fn_131 {
  public static __SdfOutcome<@__sdf_public_type_99[], string> @__sdf_public_fn_131(@__sdf_public_type_112[] @entries, @__sdf_public_type_105 @wanted, string[] @roles, ulong @maxSteps, ulong @maxOrigins) {
    object __sdf_return_token = new object();
    try {
    var @__sdf_local_68 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_459 = ((global::System.Func<@__sdf_public_type_112[]>)(() => {
    _ = default(SdfUnitValue);
    return @entries;
}))();
    _ = @__sdf_local_459;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_459);
}))();
    _ = @__sdf_local_68;
    var @__sdf_local_69 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 18446744073709551615UL;
}))();
    _ = @__sdf_local_69;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    var __sdf_match_21 = @__sdf_public_fn_128(((global::System.Func<@__sdf_public_type_112[]>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_112[]>)(() => {
    _ = default(SdfUnitValue);
    return @entries;
}))();
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_68;
}))();
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_69;
}))());
    _ = __sdf_match_21;
switch ((__sdf_match_21).sdf_tag) {
case 2: {
    var @__sdf_local_70 = (__sdf_match_21).sdf_failure;
    _ = @__sdf_local_70;
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_99[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_70;
}))()};
}))());
}
case 1: {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    var @__sdf_local_71 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    var @__sdf_local_460 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return @wanted;
}))();
}))();
    _ = @__sdf_local_460;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_105[] {@__sdf_local_460};
}))();
    _ = @__sdf_local_71;
    var @__sdf_local_72 = ((global::System.Func<@__sdf_public_type_99[]>)(() => {
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_99[] {};
}))();
    _ = @__sdf_local_72;
    var @__sdf_local_73 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 0UL;
}))();
    _ = @__sdf_local_73;
    while (SdfLoopCondition(((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<bool>)(() => {
var __sdf_condition_98 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_463 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_462 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_71;
}))();
    _ = @__sdf_local_462;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_462);
}))();
    _ = @__sdf_local_463;
    var @__sdf_local_464 = ((global::System.Func<int, ulong>)(__sdf_value => checked((ulong)__sdf_value)))(((global::System.Func<int>)(() => {
    _ = default(SdfUnitValue);
    return 0;
}))());
    _ = @__sdf_local_464;
    _ = default(SdfUnitValue);
    return (@__sdf_local_463 > @__sdf_local_464);
}))();
if (__sdf_condition_98) {
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_132 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_465 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_73;
}))();
    _ = @__sdf_local_465;
    var @__sdf_local_466 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @maxSteps;
}))();
    _ = @__sdf_local_466;
    _ = default(SdfUnitValue);
    return (@__sdf_local_465 >= @__sdf_local_466);
}))();
if (__sdf_condition_132) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_99[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "trace-limit";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    _ = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_469 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_467 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_73;
}))();
    _ = @__sdf_local_467;
    var @__sdf_local_468 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_468;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_467, @__sdf_local_468, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_469;
    _ = default(SdfUnitValue);
    @__sdf_local_73 = @__sdf_local_469;
    return @__sdf_local_73;
}))();
    var @__sdf_local_74 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_105>)(() => {
    var @__sdf_local_470 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_71;
}))();
    _ = @__sdf_local_470;
    var @__sdf_local_471 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 0UL;
}))();
    _ = @__sdf_local_471;
    _ = default(SdfUnitValue);
    return SdfSeq_read(@__sdf_local_470, @__sdf_local_471);
}))();
}))();
    _ = @__sdf_local_74;
    var @__sdf_local_75 = ((global::System.Func<__SdfMaybe<ulong>>)(() => {
    return @__sdf_public_fn_126(@entries, @__sdf_local_74, @__sdf_local_68);
}))();
    _ = @__sdf_local_75;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    var __sdf_match_225 = ((global::System.Func<__SdfMaybe<ulong>>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_75;
}))();
    _ = __sdf_match_225;
switch ((__sdf_match_225).sdf_tag) {
case 1: {
    var @__sdf_local_76 = (__sdf_match_225).sdf_payload;
    _ = @__sdf_local_76;
    {
    }
    var @__sdf_local_77 = ((global::System.Func<@__sdf_public_type_112>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<@__sdf_public_type_112>)(() => {
    var @__sdf_local_472 = ((global::System.Func<@__sdf_public_type_112[]>)(() => {
    _ = default(SdfUnitValue);
    return @entries;
}))();
    _ = @__sdf_local_472;
    var @__sdf_local_473 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_76;
}))();
    _ = @__sdf_local_473;
    _ = default(SdfUnitValue);
    return SdfSeq_read(@__sdf_local_472, @__sdf_local_473);
}))();
}))();
    _ = @__sdf_local_77;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_263 = ((global::System.Func<bool>)(() => {
    var @__sdf_local_479 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_475 = ((global::System.Func<@__sdf_public_type_99[]>)(() => {
    var @__sdf_local_474 = ((global::System.Func<@__sdf_public_type_112>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_77;
}))();
    _ = @__sdf_local_474;
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@__sdf_local_474).@__sdf_field_115, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))();
    _ = @__sdf_local_475;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_475);
}))();
    _ = @__sdf_local_479;
    var @__sdf_local_480 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_477 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @maxOrigins;
}))();
    _ = @__sdf_local_477;
    var @__sdf_local_478 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_476 = ((global::System.Func<@__sdf_public_type_99[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_72;
}))();
    _ = @__sdf_local_476;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_476);
}))();
    _ = @__sdf_local_478;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_477, @__sdf_local_478, '-', ulong.MinValue));
}))();
    _ = @__sdf_local_480;
    _ = default(SdfUnitValue);
    return (@__sdf_local_479 > @__sdf_local_480);
}))();
if (__sdf_condition_263) {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_99[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "origin-limit";
}))()};
}))());
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    _ = ((global::System.Func<@__sdf_public_type_99[]>)(() => {
    var @__sdf_local_481 = ((global::System.Func<@__sdf_public_type_99[]>)(() => {
    return @__sdf_public_fn_130(@__sdf_local_72, (@__sdf_local_77).@__sdf_field_115);
}))();
    _ = @__sdf_local_481;
    _ = default(SdfUnitValue);
    @__sdf_local_72 = @__sdf_local_481;
    return @__sdf_local_72;
}))();
    var @__sdf_local_78 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_105[] {};
}))();
    _ = @__sdf_local_78;
    foreach (var __sdf_each_79 in ((global::System.Func<@__sdf_public_type_109[]>)(() => {
    var @__sdf_local_482 = ((global::System.Func<@__sdf_public_type_112>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_77;
}))();
    _ = @__sdf_local_482;
    _ = default(SdfUnitValue);
    return SdfSeq_copy((@__sdf_local_482).@__sdf_field_116, (__sdf_copy_0) => {
    return __sdf_copy_0;
});
}))()) {
    var @__sdf_local_79 = __sdf_each_79;
    _ = @__sdf_local_79;
    _ = ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return ((global::System.Func<SdfUnitValue>)(() => {
var __sdf_condition_371 = ((global::System.Func<bool>)(() => {
    return @__sdf_public_fn_127(@roles, (@__sdf_local_79).@__sdf_field_110);
}))();
if (__sdf_condition_371) {
    _ = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    var @__sdf_local_486 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    var __sdf_arg_378_1 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    var @__sdf_local_485 = ((global::System.Func<@__sdf_public_type_105>)(() => {
    var @__sdf_local_484 = ((global::System.Func<@__sdf_public_type_109>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_79;
}))();
    _ = @__sdf_local_484;
    _ = default(SdfUnitValue);
    return (@__sdf_local_484).@__sdf_field_111;
}))();
    _ = @__sdf_local_485;
    _ = default(SdfUnitValue);
    return new @__sdf_public_type_105[] {@__sdf_local_485};
}))();
    _ = __sdf_arg_378_1;
    return @__sdf_public_fn_129(@__sdf_local_78, __sdf_arg_378_1);
}))();
    _ = @__sdf_local_486;
    _ = default(SdfUnitValue);
    @__sdf_local_78 = @__sdf_local_486;
    return @__sdf_local_78;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
} else {
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
}))();
}))();
    }
    var @__sdf_local_81 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    _ = default(SdfUnitValue);
    return SdfSeq_generate(((global::System.Func<ulong>)(() => {
    var @__sdf_local_488 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_487 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_71;
}))();
    _ = @__sdf_local_487;
    _ = default(SdfUnitValue);
    return SdfSeq_len(@__sdf_local_487);
}))();
    _ = @__sdf_local_488;
    var @__sdf_local_489 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_489;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_488, @__sdf_local_489, '-', ulong.MinValue));
}))(), (@__sdf_local_80) => {
    return ((global::System.Func<@__sdf_public_type_105>)(() => {
    var @__sdf_local_492 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_71;
}))();
    _ = @__sdf_local_492;
    var @__sdf_local_493 = ((global::System.Func<ulong>)(() => {
    var @__sdf_local_490 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_80;
}))();
    _ = @__sdf_local_490;
    var @__sdf_local_491 = ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return 1UL;
}))();
    _ = @__sdf_local_491;
    _ = default(SdfUnitValue);
    return ((ulong)SdfIntegerOp(@__sdf_local_490, @__sdf_local_491, '+', ulong.MinValue));
}))();
    _ = @__sdf_local_493;
    _ = default(SdfUnitValue);
    return SdfSeq_read(@__sdf_local_492, @__sdf_local_493);
}))();
});
}))();
    _ = @__sdf_local_81;
    _ = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    var @__sdf_local_494 = ((global::System.Func<@__sdf_public_type_105[]>)(() => {
    return @__sdf_public_fn_129(@__sdf_local_78, @__sdf_local_81);
}))();
    _ = @__sdf_local_494;
    _ = default(SdfUnitValue);
    @__sdf_local_71 = @__sdf_local_494;
    return @__sdf_local_71;
}))();
    return ((global::System.Func<SdfUnitValue>)(() => {
    _ = default(SdfUnitValue);
    return default(SdfUnitValue);
}))();
}
case 0: {
    {
    throw new __SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99[], string>>(__sdf_return_token, ((global::System.Func<__SdfOutcome<@__sdf_public_type_99[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99[], string>{sdf_tag = 2, sdf_failure = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "unknown-element";
}))()};
}))());
    }
}
}
throw new global::System.InvalidOperationException("invalid match tag");
}))();
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return true;
}))();
} else {
    return ((global::System.Func<bool>)(() => {
    _ = default(SdfUnitValue);
    return false;
}))();
}
}))();
}))())) {
    }
    return ((global::System.Func<__SdfOutcome<@__sdf_public_type_99[], string>>)(() => {
    _ = default(SdfUnitValue);
    return new __SdfOutcome<@__sdf_public_type_99[], string>{sdf_tag = 1, sdf_success = ((global::System.Func<@__sdf_public_type_99[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_72;
}))()};
}))();
    } catch (__SdfFunctionReturn<__SdfOutcome<@__sdf_public_type_99[], string>> transfer) when (global::System.Object.ReferenceEquals(transfer.Token, __sdf_return_token)) { return transfer.Value; }
  }
  }
  private static __SdfOutcome<@__sdf_public_type_99[], string> @__sdf_public_fn_132(@__sdf_public_type_112[] @entries, @__sdf_public_type_105 @wanted, ulong @maxSteps, ulong @maxOrigins) => __SdfFunctionBody___sdf_public_fn_132.@__sdf_public_fn_132(@entries, @wanted, @maxSteps, @maxOrigins);
  private static class __SdfFunctionBody___sdf_public_fn_132 {
  public static __SdfOutcome<@__sdf_public_type_99[], string> @__sdf_public_fn_132(@__sdf_public_type_112[] @entries, @__sdf_public_type_105 @wanted, ulong @maxSteps, ulong @maxOrigins) {
    var @__sdf_local_86 = ((global::System.Func<string[]>)(() => {
    var @__sdf_local_495 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "emitted_from";
}))();
    _ = @__sdf_local_495;
    var @__sdf_local_496 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "derived_from";
}))();
    _ = @__sdf_local_496;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_495, @__sdf_local_496};
}))();
    _ = @__sdf_local_86;
    return @__sdf_public_fn_131(((global::System.Func<@__sdf_public_type_112[]>)(() => {
    _ = default(SdfUnitValue);
    return @entries;
}))(), ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return @wanted;
}))(), ((global::System.Func<string[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_86;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @maxSteps;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @maxOrigins;
}))());
  }
  }
  private static __SdfOutcome<@__sdf_public_type_99[], string> @__sdf_public_fn_133(@__sdf_public_type_112[] @entries, @__sdf_public_type_105 @wanted, ulong @maxSteps, ulong @maxOrigins) => __SdfFunctionBody___sdf_public_fn_133.@__sdf_public_fn_133(@entries, @wanted, @maxSteps, @maxOrigins);
  private static class __SdfFunctionBody___sdf_public_fn_133 {
  public static __SdfOutcome<@__sdf_public_type_99[], string> @__sdf_public_fn_133(@__sdf_public_type_112[] @entries, @__sdf_public_type_105 @wanted, ulong @maxSteps, ulong @maxOrigins) {
    var @__sdf_local_91 = ((global::System.Func<string[]>)(() => {
    var @__sdf_local_497 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "emitted_from";
}))();
    _ = @__sdf_local_497;
    var @__sdf_local_498 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "constructed_at";
}))();
    _ = @__sdf_local_498;
    var @__sdf_local_499 = ((global::System.Func<string>)(() => {
    _ = default(SdfUnitValue);
    return "transformed_by";
}))();
    _ = @__sdf_local_499;
    _ = default(SdfUnitValue);
    return new string[] {@__sdf_local_497, @__sdf_local_498, @__sdf_local_499};
}))();
    _ = @__sdf_local_91;
    return @__sdf_public_fn_131(((global::System.Func<@__sdf_public_type_112[]>)(() => {
    _ = default(SdfUnitValue);
    return @entries;
}))(), ((global::System.Func<@__sdf_public_type_105>)(() => {
    _ = default(SdfUnitValue);
    return @wanted;
}))(), ((global::System.Func<string[]>)(() => {
    _ = default(SdfUnitValue);
    return @__sdf_local_91;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @maxSteps;
}))(), ((global::System.Func<ulong>)(() => {
    _ = default(SdfUnitValue);
    return @maxOrigins;
}))());
  }
  }
}

#nullable enable
public sealed record @Position {
public required ulong @Offset {get; init;}
public required ulong @Line {get; init;}
public required ulong @Column {get; init;}
}
public static partial class Api {
private static __sdf_public_type_92 __sdf_public_in_92(@Position value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_92 {
@__sdf_field_93 = value.@Offset,
@__sdf_field_94 = value.@Line,
@__sdf_field_95 = value.@Column,
};
}
private static @Position __sdf_public_out_92(__sdf_public_type_92 value) {
return new @Position {
@Offset = value.@__sdf_field_93,
@Line = value.@__sdf_field_94,
@Column = value.@__sdf_field_95,
};
}
}
public sealed record @TextRange {
public required global::@provenance.@Position @Start {get; init;}
public required global::@provenance.@Position @End {get; init;}
}
public static partial class Api {
private static __sdf_public_type_96 __sdf_public_in_96(@TextRange value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_96 {
@__sdf_field_97 = __sdf_public_in_92(value.@Start),
@__sdf_field_98 = __sdf_public_in_92(value.@End),
};
}
private static @TextRange __sdf_public_out_96(__sdf_public_type_96 value) {
return new @TextRange {
@Start = __sdf_public_out_92(value.@__sdf_field_97),
@End = __sdf_public_out_92(value.@__sdf_field_98),
};
}
}
public sealed record @Location {
public required string @Source {get; init;}
public required ulong @Start {get; init;}
public required ulong @End {get; init;}
public required __SdfPublicRuntime.SdfPresence<global::@provenance.@TextRange> @Text {get; init;}
public required byte[] @Bytes {get; init;}
}
public static partial class Api {
private static __sdf_public_type_99 __sdf_public_in_99(@Location value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_99 {
@__sdf_field_100 = __sdf_public_string(value.@Source),
@__sdf_field_101 = value.@Start,
@__sdf_field_102 = value.@End,
@__sdf_field_103 = __sdf_public_in_maybe(value.@Text, __sdf_item_0 => __sdf_public_in_96(__sdf_item_0)),
@__sdf_field_104 = __sdf_public_bytes(value.@Bytes),
};
}
private static @Location __sdf_public_out_99(__sdf_public_type_99 value) {
return new @Location {
@Source = value.@__sdf_field_100,
@Start = value.@__sdf_field_101,
@End = value.@__sdf_field_102,
@Text = __sdf_public_out_maybe(value.@__sdf_field_103, __sdf_item_0 => __sdf_public_out_96(__sdf_item_0)),
@Bytes = __sdf_public_bytes(value.@__sdf_field_104),
};
}
}
public sealed record @ElementRef {
public required string @Artifact {get; init;}
public required string @Revision {get; init;}
public required string @Element {get; init;}
}
public static partial class Api {
private static __sdf_public_type_105 __sdf_public_in_105(@ElementRef value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_105 {
@__sdf_field_106 = __sdf_public_string(value.@Artifact),
@__sdf_field_107 = __sdf_public_string(value.@Revision),
@__sdf_field_108 = __sdf_public_string(value.@Element),
};
}
private static @ElementRef __sdf_public_out_105(__sdf_public_type_105 value) {
return new @ElementRef {
@Artifact = value.@__sdf_field_106,
@Revision = value.@__sdf_field_107,
@Element = value.@__sdf_field_108,
};
}
}
public sealed record @Relation {
public required string @Role {get; init;}
public required global::@provenance.@ElementRef @Parent {get; init;}
}
public static partial class Api {
private static __sdf_public_type_109 __sdf_public_in_109(@Relation value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_109 {
@__sdf_field_110 = __sdf_public_string(value.@Role),
@__sdf_field_111 = __sdf_public_in_105(value.@Parent),
};
}
private static @Relation __sdf_public_out_109(__sdf_public_type_109 value) {
return new @Relation {
@Role = value.@__sdf_field_110,
@Parent = __sdf_public_out_105(value.@__sdf_field_111),
};
}
}
public sealed record @Entry {
public required global::@provenance.@ElementRef @Element {get; init;}
public required string @Kind {get; init;}
public required global::@provenance.@Location[] @Locations {get; init;}
public required global::@provenance.@Relation[] @Relations {get; init;}
}
public static partial class Api {
private static __sdf_public_type_112 __sdf_public_in_112(@Entry value) {
if (value is null) throw new __SdfPublicRuntime.SdfTrap();
return new __sdf_public_type_112 {
@__sdf_field_113 = __sdf_public_in_105(value.@Element),
@__sdf_field_114 = __sdf_public_string(value.@Kind),
@__sdf_field_115 = __sdf_public_sequence(value.@Locations, __sdf_item_0 => __sdf_public_in_99(__sdf_item_0)),
@__sdf_field_116 = __sdf_public_sequence(value.@Relations, __sdf_item_0 => __sdf_public_in_109(__sdf_item_0)),
};
}
private static @Entry __sdf_public_out_112(__sdf_public_type_112 value) {
return new @Entry {
@Element = __sdf_public_out_105(value.@__sdf_field_113),
@Kind = value.@__sdf_field_114,
@Locations = __sdf_public_sequence(value.@__sdf_field_115, __sdf_item_0 => __sdf_public_out_99(__sdf_item_0)),
@Relations = __sdf_public_sequence(value.@__sdf_field_116, __sdf_item_0 => __sdf_public_out_109(__sdf_item_0)),
};
}
}
public static partial class Api {
private static __SdfValueSlot<T> __sdf_public_output<T>(object slot, global::System.Func<T> read, global::System.Action<T> write) =>
    slot is null ? throw new __SdfPublicRuntime.SdfTrap() : new(read, write);
private static SdfUnitValue __sdf_public_in_unit(__SdfPublicRuntime.SdfUnitValue value) => new();
private static __SdfPublicRuntime.SdfUnitValue __sdf_public_out_unit(SdfUnitValue value) => new();
private static string __sdf_public_string(string value) {
    try { SdfValidateString(value); } catch (global::System.ArgumentException) { throw new __SdfPublicRuntime.SdfTrap(); }
    return value;
}
private static byte[] __sdf_public_bytes(byte[] value) =>
    value is null ? throw new __SdfPublicRuntime.SdfTrap() : (byte[])value.Clone();
private static B[] __sdf_public_sequence<A,B>(A[] value, global::System.Converter<A,B> convert) =>
    value is null ? throw new __SdfPublicRuntime.SdfTrap() : global::System.Array.ConvertAll(value, convert);
private static __SdfMaybe<T> __sdf_public_in_nullable<T>(T? value) where T : struct =>
    value.HasValue ? new() { sdf_tag = 1, sdf_payload = value.Value } : default;
private static T? __sdf_public_out_nullable<T>(__SdfMaybe<T> value) where T : struct =>
    value.sdf_tag == 1 ? value.sdf_payload : null;
private static __SdfMaybe<B> __sdf_public_in_maybe<A,B>(__SdfPublicRuntime.SdfPresence<A> value, global::System.Func<A,B> convert) =>
    value.HasValue ? new() { sdf_tag = 1, sdf_payload = convert(value.Value!) } : default;
private static __SdfPublicRuntime.SdfPresence<B> __sdf_public_out_maybe<A,B>(__SdfMaybe<A> value, global::System.Func<A,B> convert) =>
    value.sdf_tag == 1 ? new(true, convert(value.sdf_payload)) : new(false, default);
private static __SdfOutcome<B,F> __sdf_public_in_result<A,E,B,F>(__SdfPublicRuntime.SdfResult<A,E> value,
    global::System.Func<A,B> success, global::System.Func<E,F> failure) =>
    value.IsOk ? new() { sdf_tag = 1, sdf_success = success(value.Value!) } : new() { sdf_tag = 2, sdf_failure = failure(value.Error!) };
private static __SdfPublicRuntime.SdfResult<B,F> __sdf_public_out_result<A,E,B,F>(__SdfOutcome<A,E> value,
    global::System.Func<A,B> success, global::System.Func<E,F> failure) => value.sdf_tag switch {
        1 => new(true, success(value.sdf_success), default),
        2 => new(false, default, failure(value.sdf_failure)),
        _ => throw new __SdfPublicRuntime.SdfTrap(),
    };

public static __SdfPublicRuntime.SdfResult<global::@provenance.@Location, string> @BinaryLocation(string @source, byte[] @input, ulong @start, ulong @end) => __sdf_public_out_result(__sdf_public_fn_117(__sdf_public_string(@source), __sdf_public_bytes(@input), @start, @end), __sdf_item_0 => __sdf_public_out_99(__sdf_item_0), __sdf_item_0 => __sdf_item_0);
public static __SdfPublicRuntime.SdfResult<global::@provenance.@Position, string> @TextPosition(byte[] @input, ulong @offset) => __sdf_public_out_result(__sdf_public_fn_118(__sdf_public_bytes(@input), @offset), __sdf_item_0 => __sdf_public_out_92(__sdf_item_0), __sdf_item_0 => __sdf_item_0);
public static __SdfPublicRuntime.SdfResult<global::@provenance.@Location, string> @TextLocation(string @source, byte[] @input, ulong @start, ulong @end) => __sdf_public_out_result(__sdf_public_fn_119(__sdf_public_string(@source), __sdf_public_bytes(@input), @start, @end), __sdf_item_0 => __sdf_public_out_99(__sdf_item_0), __sdf_item_0 => __sdf_item_0);
public static global::@provenance.@Location @DetachLocation(global::@provenance.@Location @location) => __sdf_public_out_99(__sdf_public_fn_120(__sdf_public_in_99(@location)));
public static __SdfPublicRuntime.SdfResult<global::@provenance.@ElementRef, string> @MakeElementRef(string @artifact, string @revision, string @element) => __sdf_public_out_result(__sdf_public_fn_123(__sdf_public_string(@artifact), __sdf_public_string(@revision), __sdf_public_string(@element)), __sdf_item_0 => __sdf_public_out_105(__sdf_item_0), __sdf_item_0 => __sdf_item_0);
public static __SdfPublicRuntime.SdfResult<global::@provenance.@Relation, string> @MakeRelation(string @role, global::@provenance.@ElementRef @parent) => __sdf_public_out_result(__sdf_public_fn_124(__sdf_public_string(@role), __sdf_public_in_105(@parent)), __sdf_item_0 => __sdf_public_out_109(__sdf_item_0), __sdf_item_0 => __sdf_item_0);
public static __SdfPublicRuntime.SdfResult<global::@provenance.@Entry, string> @MakeEntry(global::@provenance.@ElementRef @element, string @kind, global::@provenance.@Location[] @locations, global::@provenance.@Relation[] @relations) => __sdf_public_out_result(__sdf_public_fn_125(__sdf_public_in_105(@element), __sdf_public_string(@kind), __sdf_public_sequence(@locations, __sdf_item_0 => __sdf_public_in_99(__sdf_item_0)), __sdf_public_sequence(@relations, __sdf_item_0 => __sdf_public_in_109(__sdf_item_0))), __sdf_item_0 => __sdf_public_out_112(__sdf_item_0), __sdf_item_0 => __sdf_item_0);
public static __SdfPublicRuntime.SdfResult<bool, string> @Validate(global::@provenance.@Entry[] @entries, ulong @maxEntries, ulong @maxLinks) => __sdf_public_out_result(__sdf_public_fn_128(__sdf_public_sequence(@entries, __sdf_item_0 => __sdf_public_in_112(__sdf_item_0)), @maxEntries, @maxLinks), __sdf_item_0 => __sdf_item_0, __sdf_item_0 => __sdf_item_0);
public static __SdfPublicRuntime.SdfResult<global::@provenance.@Location[], string> @TraceOrigins(global::@provenance.@Entry[] @entries, global::@provenance.@ElementRef @wanted, string[] @roles, ulong @maxSteps, ulong @maxOrigins) => __sdf_public_out_result(__sdf_public_fn_131(__sdf_public_sequence(@entries, __sdf_item_0 => __sdf_public_in_112(__sdf_item_0)), __sdf_public_in_105(@wanted), __sdf_public_sequence(@roles, __sdf_item_0 => __sdf_public_string(__sdf_item_0)), @maxSteps, @maxOrigins), __sdf_item_0 => __sdf_public_sequence(__sdf_item_0, __sdf_item_1 => __sdf_public_out_99(__sdf_item_1)), __sdf_item_0 => __sdf_item_0);
public static __SdfPublicRuntime.SdfResult<global::@provenance.@Location[], string> @TraceAuthored(global::@provenance.@Entry[] @entries, global::@provenance.@ElementRef @wanted, ulong @maxSteps, ulong @maxOrigins) => __sdf_public_out_result(__sdf_public_fn_132(__sdf_public_sequence(@entries, __sdf_item_0 => __sdf_public_in_112(__sdf_item_0)), __sdf_public_in_105(@wanted), @maxSteps, @maxOrigins), __sdf_item_0 => __sdf_public_sequence(__sdf_item_0, __sdf_item_1 => __sdf_public_out_99(__sdf_item_1)), __sdf_item_0 => __sdf_item_0);
public static __SdfPublicRuntime.SdfResult<global::@provenance.@Location[], string> @TraceConstruction(global::@provenance.@Entry[] @entries, global::@provenance.@ElementRef @wanted, ulong @maxSteps, ulong @maxOrigins) => __sdf_public_out_result(__sdf_public_fn_133(__sdf_public_sequence(@entries, __sdf_item_0 => __sdf_public_in_112(__sdf_item_0)), __sdf_public_in_105(@wanted), @maxSteps, @maxOrigins), __sdf_item_0 => __sdf_public_sequence(__sdf_item_0, __sdf_item_1 => __sdf_public_out_99(__sdf_item_1)), __sdf_item_0 => __sdf_item_0);
}
