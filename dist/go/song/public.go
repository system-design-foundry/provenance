package provenance
import (
"unicode/utf8"
__sdf_runtime "github.com/system-design-foundry/provenance/dist/go/song-runtime"
)
func __sdf_public_character(value rune) rune {
    if !utf8.ValidRune(value) { panic(__sdf_runtime.SdfTrap{}) }
    return value
}
func __sdf_public_string(value string) string {
    if !utf8.ValidString(value) { panic(__sdf_runtime.SdfTrap{}) }
    return value
}
func __sdf_public_sequence[A, B any](value []A, convert func(A) B) []B {
    copied := make([]B, len(value))
    for i, item := range value { copied[i] = convert(item) }
    return copied
}
func __sdf_public_in_maybe[A, B any](value __sdf_runtime.SdfPresence[A], convert func(A) B) __sdf_maybe[B] {
    if value.Present { return __sdf_maybe[B]{sdf_tag: 1, sdf_payload: convert(value.Value)} }
    return __sdf_maybe[B]{}
}
func __sdf_public_out_maybe[A, B any](value __sdf_maybe[A], convert func(A) B) __sdf_runtime.SdfPresence[B] {
    if value.sdf_tag == 1 { return __sdf_runtime.SdfPresence[B]{Present: true, Value: convert(value.sdf_payload)} }
    return __sdf_runtime.SdfPresence[B]{}
}
func __sdf_public_in_result[A, E, B, F any](value __sdf_runtime.SdfResult[A, E],
    success func(A) B, failure func(E) F) __sdf_outcome[B, F] {
    if value.IsOk { return __sdf_outcome[B, F]{sdf_tag: 1, sdf_success: success(value.Value)} }
    return __sdf_outcome[B, F]{sdf_tag: 2, sdf_failure: failure(value.Error)}
}
func __sdf_public_out_result[A, E, B, F any](value __sdf_outcome[A, E],
    success func(A) B, failure func(E) F) __sdf_runtime.SdfResult[B, F] {
    switch value.sdf_tag {
    case 1: return __sdf_runtime.SdfResult[B, F]{IsOk: true, Value: success(value.sdf_success)}
    case 2: return __sdf_runtime.SdfResult[B, F]{Error: failure(value.sdf_failure)}
    default: panic(__sdf_runtime.SdfTrap{})
    }
}


type Position struct {
Offset uint64
Line uint64
Column uint64
}
func __sdf_public_in_92(value Position) __sdf_public_type_92 {
return __sdf_public_type_92{
__sdf_field_93: value.Offset,
__sdf_field_94: value.Line,
__sdf_field_95: value.Column,
}
}
func __sdf_public_out_92(value __sdf_public_type_92) Position {
return Position{
Offset: value.__sdf_field_93,
Line: value.__sdf_field_94,
Column: value.__sdf_field_95,
}
}
type TextRange struct {
Start Position
End Position
}
func __sdf_public_in_96(value TextRange) __sdf_public_type_96 {
return __sdf_public_type_96{
__sdf_field_97: __sdf_public_in_92(value.Start),
__sdf_field_98: __sdf_public_in_92(value.End),
}
}
func __sdf_public_out_96(value __sdf_public_type_96) TextRange {
return TextRange{
Start: __sdf_public_out_92(value.__sdf_field_97),
End: __sdf_public_out_92(value.__sdf_field_98),
}
}
type Location struct {
Source string
Start uint64
End uint64
Text __sdf_runtime.SdfPresence[TextRange]
Bytes []byte
}
func __sdf_public_in_99(value Location) __sdf_public_type_99 {
return __sdf_public_type_99{
__sdf_field_100: __sdf_public_string(value.Source),
__sdf_field_101: value.Start,
__sdf_field_102: value.End,
__sdf_field_103: __sdf_public_in_maybe(value.Text, func(value TextRange) __sdf_public_type_96 { return __sdf_public_in_96(value) }),
__sdf_field_104: append([]byte(nil), value.Bytes...),
}
}
func __sdf_public_out_99(value __sdf_public_type_99) Location {
return Location{
Source: __sdf_public_string(value.__sdf_field_100),
Start: value.__sdf_field_101,
End: value.__sdf_field_102,
Text: __sdf_public_out_maybe(value.__sdf_field_103, func(value __sdf_public_type_96) TextRange { return __sdf_public_out_96(value) }),
Bytes: append([]byte(nil), value.__sdf_field_104...),
}
}
type ElementRef struct {
Artifact string
Revision string
Element string
}
func __sdf_public_in_105(value ElementRef) __sdf_public_type_105 {
return __sdf_public_type_105{
__sdf_field_106: __sdf_public_string(value.Artifact),
__sdf_field_107: __sdf_public_string(value.Revision),
__sdf_field_108: __sdf_public_string(value.Element),
}
}
func __sdf_public_out_105(value __sdf_public_type_105) ElementRef {
return ElementRef{
Artifact: __sdf_public_string(value.__sdf_field_106),
Revision: __sdf_public_string(value.__sdf_field_107),
Element: __sdf_public_string(value.__sdf_field_108),
}
}
type Relation struct {
Role string
Parent ElementRef
}
func __sdf_public_in_109(value Relation) __sdf_public_type_109 {
return __sdf_public_type_109{
__sdf_field_110: __sdf_public_string(value.Role),
__sdf_field_111: __sdf_public_in_105(value.Parent),
}
}
func __sdf_public_out_109(value __sdf_public_type_109) Relation {
return Relation{
Role: __sdf_public_string(value.__sdf_field_110),
Parent: __sdf_public_out_105(value.__sdf_field_111),
}
}
type Entry struct {
Element ElementRef
Kind string
Locations []Location
Relations []Relation
}
func __sdf_public_in_112(value Entry) __sdf_public_type_112 {
return __sdf_public_type_112{
__sdf_field_113: __sdf_public_in_105(value.Element),
__sdf_field_114: __sdf_public_string(value.Kind),
__sdf_field_115: __sdf_public_sequence(value.Locations, func(value Location) __sdf_public_type_99 { return __sdf_public_in_99(value) }),
__sdf_field_116: __sdf_public_sequence(value.Relations, func(value Relation) __sdf_public_type_109 { return __sdf_public_in_109(value) }),
}
}
func __sdf_public_out_112(value __sdf_public_type_112) Entry {
return Entry{
Element: __sdf_public_out_105(value.__sdf_field_113),
Kind: __sdf_public_string(value.__sdf_field_114),
Locations: __sdf_public_sequence(value.__sdf_field_115, func(value __sdf_public_type_99) Location { return __sdf_public_out_99(value) }),
Relations: __sdf_public_sequence(value.__sdf_field_116, func(value __sdf_public_type_109) Relation { return __sdf_public_out_109(value) }),
}
}
func BinaryLocation(arg_0 string, arg_1 []byte, arg_2 uint64, arg_3 uint64) __sdf_runtime.SdfResult[Location, string] { return __sdf_public_out_result(__sdf_public_fn_117(__sdf_public_string(arg_0), append([]byte(nil), arg_1...), arg_2, arg_3), func(value __sdf_public_type_99) Location { return __sdf_public_out_99(value) }, func(value string) string { return __sdf_public_string(value) }) }
func TextPosition(arg_4 []byte, arg_5 uint64) __sdf_runtime.SdfResult[Position, string] { return __sdf_public_out_result(__sdf_public_fn_118(append([]byte(nil), arg_4...), arg_5), func(value __sdf_public_type_92) Position { return __sdf_public_out_92(value) }, func(value string) string { return __sdf_public_string(value) }) }
func TextLocation(arg_16 string, arg_17 []byte, arg_18 uint64, arg_19 uint64) __sdf_runtime.SdfResult[Location, string] { return __sdf_public_out_result(__sdf_public_fn_119(__sdf_public_string(arg_16), append([]byte(nil), arg_17...), arg_18, arg_19), func(value __sdf_public_type_99) Location { return __sdf_public_out_99(value) }, func(value string) string { return __sdf_public_string(value) }) }
func DetachLocation(arg_29 Location) Location { return __sdf_public_out_99(__sdf_public_fn_120(__sdf_public_in_99(arg_29))) }
func MakeElementRef(arg_33 string, arg_34 string, arg_35 string) __sdf_runtime.SdfResult[ElementRef, string] { return __sdf_public_out_result(__sdf_public_fn_123(__sdf_public_string(arg_33), __sdf_public_string(arg_34), __sdf_public_string(arg_35)), func(value __sdf_public_type_105) ElementRef { return __sdf_public_out_105(value) }, func(value string) string { return __sdf_public_string(value) }) }
func MakeRelation(arg_36 string, arg_37 ElementRef) __sdf_runtime.SdfResult[Relation, string] { return __sdf_public_out_result(__sdf_public_fn_124(__sdf_public_string(arg_36), __sdf_public_in_105(arg_37)), func(value __sdf_public_type_109) Relation { return __sdf_public_out_109(value) }, func(value string) string { return __sdf_public_string(value) }) }
func MakeEntry(arg_38 ElementRef, arg_39 string, arg_40 []Location, arg_41 []Relation) __sdf_runtime.SdfResult[Entry, string] { return __sdf_public_out_result(__sdf_public_fn_125(__sdf_public_in_105(arg_38), __sdf_public_string(arg_39), __sdf_public_sequence(arg_40, func(value Location) __sdf_public_type_99 { return __sdf_public_in_99(value) }), __sdf_public_sequence(arg_41, func(value Relation) __sdf_public_type_109 { return __sdf_public_in_109(value) })), func(value __sdf_public_type_112) Entry { return __sdf_public_out_112(value) }, func(value string) string { return __sdf_public_string(value) }) }
func Validate(arg_50 []Entry, arg_51 uint64, arg_52 uint64) __sdf_runtime.SdfResult[bool, string] { return __sdf_public_out_result(__sdf_public_fn_128(__sdf_public_sequence(arg_50, func(value Entry) __sdf_public_type_112 { return __sdf_public_in_112(value) }), arg_51, arg_52), func(value bool) bool { return value }, func(value string) string { return __sdf_public_string(value) }) }
func TraceOrigins(arg_63 []Entry, arg_64 ElementRef, arg_65 []string, arg_66 uint64, arg_67 uint64) __sdf_runtime.SdfResult[[]Location, string] { return __sdf_public_out_result(__sdf_public_fn_131(__sdf_public_sequence(arg_63, func(value Entry) __sdf_public_type_112 { return __sdf_public_in_112(value) }), __sdf_public_in_105(arg_64), __sdf_public_sequence(arg_65, func(value string) string { return __sdf_public_string(value) }), arg_66, arg_67), func(value []__sdf_public_type_99) []Location { return __sdf_public_sequence(value, func(value __sdf_public_type_99) Location { return __sdf_public_out_99(value) }) }, func(value string) string { return __sdf_public_string(value) }) }
func TraceAuthored(arg_82 []Entry, arg_83 ElementRef, arg_84 uint64, arg_85 uint64) __sdf_runtime.SdfResult[[]Location, string] { return __sdf_public_out_result(__sdf_public_fn_132(__sdf_public_sequence(arg_82, func(value Entry) __sdf_public_type_112 { return __sdf_public_in_112(value) }), __sdf_public_in_105(arg_83), arg_84, arg_85), func(value []__sdf_public_type_99) []Location { return __sdf_public_sequence(value, func(value __sdf_public_type_99) Location { return __sdf_public_out_99(value) }) }, func(value string) string { return __sdf_public_string(value) }) }
func TraceConstruction(arg_87 []Entry, arg_88 ElementRef, arg_89 uint64, arg_90 uint64) __sdf_runtime.SdfResult[[]Location, string] { return __sdf_public_out_result(__sdf_public_fn_133(__sdf_public_sequence(arg_87, func(value Entry) __sdf_public_type_112 { return __sdf_public_in_112(value) }), __sdf_public_in_105(arg_88), arg_89, arg_90), func(value []__sdf_public_type_99) []Location { return __sdf_public_sequence(value, func(value __sdf_public_type_99) Location { return __sdf_public_out_99(value) }) }, func(value string) string { return __sdf_public_string(value) }) }
