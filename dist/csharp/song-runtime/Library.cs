#nullable enable
namespace @provenance_runtime;
public sealed class SdfTrap : global::System.Exception {}
public readonly record struct SdfUnitValue;
public readonly record struct SdfPresence<T>(bool HasValue,T? Value);
public readonly record struct SdfResult<T,E>(bool IsOk,T? Value,E? Error);
public sealed class SdfOutput<T> {
    private T? stored;
    private bool initialized;
    private readonly global::System.Func<T>? read;
    private readonly global::System.Action<T>? write;

    public SdfOutput() {}
    public SdfOutput(T value) { stored = value; initialized = true; }
    private SdfOutput(global::System.Func<T> read, global::System.Action<T> write) {
        this.read = read;
        this.write = write;
    }
    public static SdfOutput<T> Bind(global::System.Func<T> read, global::System.Action<T> write) => new(read, write);
    public T Value {
        get => read is not null ? read() : initialized ? stored! : throw new SdfTrap();
        set {
            if (write is not null) { write(value); }
            else { stored = value; initialized = true; }
        }
    }
}
public sealed class SdfByteStorageOwner {
    private byte[]? bytes;
    private SdfByteStorageOwner(byte[] bytes) { this.bytes = bytes; }
    public static SdfByteStorageOwner CopyFrom(global::System.ArraySegment<byte> source) =>
        new(source.ToArray());
    public static global::System.ArraySegment<byte> Take(SdfByteStorageOwner? owner) {
        if (owner is null) throw new SdfTrap();
        return new(global::System.Threading.Interlocked.Exchange(ref owner.bytes, null) ?? throw new SdfTrap());
    }
}
#nullable enable
public sealed class SdfRaisedError : global::System.Exception {
    private sealed record Observation(string Layout, object? Owner, object? Value);
    private readonly (string Name, uint Version)[] classifications;
    private readonly global::System.Collections.Generic.List<SdfRaisedError> cleanupFailures = new();
    private readonly Observation?[] observations = new Observation?[4];
    public object Payload { get; }
    public SdfRaisedError? Inner => InnerException as SdfRaisedError;
    public (string Name, uint Version)? Classification => classifications.Length == 0 ? null : classifications[0];
    public ulong CleanupCount => (ulong)cleanupFailures.Count;
    public global::System.Collections.Generic.IReadOnlyList<SdfRaisedError> CleanupFailures => cleanupFailures.AsReadOnly();

    public SdfRaisedError(string message, object payload, (string, uint)[] classifications, SdfRaisedError? inner = null)
        : base(message, inner) {
        Payload = payload;
        this.classifications = ((string, uint)[])classifications.Clone();
    }

    public bool Matches(string name, uint version) {
        foreach (var classification in classifications)
            if (classification.Name == name && classification.Version == version) return true;
        return false;
    }
    public void AddCleanupFailure(SdfRaisedError failure) { cleanupFailures.Add(failure); }
    public void SetObservation(uint role, string layout, object? owner, object? value) {
        observations[role] = new(layout, owner, value);
    }
    public bool Inspect(uint role, string layout, object? owner, out object? value) {
        var observation = observations[role];
        if (observation is not null && observation.Layout == layout
            && global::System.Object.ReferenceEquals(observation.Owner, owner)) {
            value = observation.Value;
            return true;
        }
        value = null;
        return false;
    }
}
#nullable restore
