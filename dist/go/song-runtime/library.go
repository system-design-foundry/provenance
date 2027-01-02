package provenance_runtime
import "sync/atomic"
// The words hold a 128-bit pattern, in two's complement for signed values.
type SdfInt128 struct { High, Low uint64 }
type SdfUInt128 struct { High, Low uint64 }
type SdfTrap struct{}
type SdfPresence[T any] struct {
    Present bool
    Value T
}
type SdfResult[T,E any] struct {
    IsOk bool
    Value T
    Error E
}
type SdfOutput[T any] struct {
    stored T
    initialized bool
    getter func() T
    setter func(T)
}
func SdfBindOutput[T any](get func() T, set func(T)) *SdfOutput[T] {
    return &SdfOutput[T]{getter: get, setter: set}
}
func (output *SdfOutput[T]) Read() T {
    if output == nil { panic(SdfTrap{}) }
    if output.getter != nil { return output.getter() }
    if !output.initialized { panic(SdfTrap{}) }
    return output.stored
}
func (output *SdfOutput[T]) Write(value T) {
    if output == nil { panic(SdfTrap{}) }
    if output.setter != nil { output.setter(value); return }
    output.stored, output.initialized = value, true
}
type SdfByteStorageOwner struct { state *atomic.Pointer[[]byte] }
func SdfCopyByteStorage(source []byte) SdfByteStorageOwner {
    copied := append([]byte(nil), source...)
    state := new(atomic.Pointer[[]byte])
    state.Store(&copied)
    return SdfByteStorageOwner{state: state}
}
func (owner SdfByteStorageOwner) Take() []byte {
    if owner.state == nil { panic(SdfTrap{}) }
    bytes := owner.state.Swap(nil)
    if bytes == nil { panic(SdfTrap{}) }
    return *bytes
}
type SdfErrorKey struct { Name string; Version uint32 }
type sdfErrorObservation struct { layout string; owner *byte; value any }
type SdfRaisedError struct {
    Message string
    Payload any
    Inner *SdfRaisedError
    classifications []SdfErrorKey
    cleanupFailures []*SdfRaisedError
    observations [4]*sdfErrorObservation
}
func NewSdfRaisedError(message string, payload any, chain []SdfErrorKey) *SdfRaisedError {
    return NewSdfWrappedError(message, payload, chain, nil)
}
func NewSdfWrappedError(message string, payload any, chain []SdfErrorKey, inner *SdfRaisedError) *SdfRaisedError {
    return &SdfRaisedError{Message: message, Payload: payload, Inner: inner, classifications: append([]SdfErrorKey(nil), chain...)}
}
func (err *SdfRaisedError) Error() string { return err.Message }
func (err *SdfRaisedError) Unwrap() error {
    if err.Inner == nil { return nil }
    return err.Inner
}
func (err *SdfRaisedError) Classification() (SdfErrorKey, bool) {
    if len(err.classifications) == 0 { return SdfErrorKey{}, false }
    return err.classifications[0], true
}
func (err *SdfRaisedError) Matches(name string, version uint32) bool {
    for _, key := range err.classifications {
        if key.Name == name && key.Version == version { return true }
    }
    return false
}
func (err *SdfRaisedError) CleanupCount() uint64 { return uint64(len(err.cleanupFailures)) }
func (err *SdfRaisedError) CleanupFailures() []*SdfRaisedError {
    return append([]*SdfRaisedError(nil), err.cleanupFailures...)
}
func (err *SdfRaisedError) AddCleanupFailure(failure *SdfRaisedError) {
    err.cleanupFailures = append(err.cleanupFailures, failure)
}
func (err *SdfRaisedError) SetObservation(role uint32, layout string, owner *byte, value any) {
    err.observations[role] = &sdfErrorObservation{layout, owner, value}
}
func (err *SdfRaisedError) Inspect(role uint32, layout string, owner *byte) (any, bool) {
    observation := err.observations[role]
    if observation != nil && observation.layout == layout && observation.owner == owner { return observation.value, true }
    return nil, false
}
