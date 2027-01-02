extern crate r#chirp_retained_bytes;
#[allow(non_snake_case, non_camel_case_types)]
mod __sdf_model {
#![allow(unused_parens)]


#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_92 {
pub r#offset: ::core::primitive::u64,
pub r#line: ::core::primitive::u64,
pub r#column: ::core::primitive::u64,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#Position(__sdf_record_fields_92);
impl ::core::ops::Deref for r#Position { type Target = __sdf_record_fields_92; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#Position {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (::core::primitive::u64,::core::primitive::u64,::core::primitive::u64,) { (self.0.r#offset,self.0.r#line,self.0.r#column,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (::core::primitive::u64,::core::primitive::u64,::core::primitive::u64,)) -> Self { Self(__sdf_record_fields_92 { r#offset: fields.0,r#line: fields.1,r#column: fields.2, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&::core::primitive::u64,&::core::primitive::u64,&::core::primitive::u64,) { (&self.0.r#offset,&self.0.r#line,&self.0.r#column,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_96 {
pub r#start: r#Position,
pub r#end: r#Position,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#TextRange(__sdf_record_fields_96);
impl ::core::ops::Deref for r#TextRange { type Target = __sdf_record_fields_96; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#TextRange {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (r#Position,r#Position,) { (self.0.r#start,self.0.r#end,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (r#Position,r#Position,)) -> Self { Self(__sdf_record_fields_96 { r#start: fields.0,r#end: fields.1, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&r#Position,&r#Position,) { (&self.0.r#start,&self.0.r#end,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_99 {
pub r#source: ::std::string::String,
pub r#start: ::core::primitive::u64,
pub r#end: ::core::primitive::u64,
pub r#text: ::core::option::Option<r#TextRange>,
pub r#bytes: __SdfBytes,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#Location(__sdf_record_fields_99);
impl ::core::ops::Deref for r#Location { type Target = __sdf_record_fields_99; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#Location {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (::std::string::String,::core::primitive::u64,::core::primitive::u64,::core::option::Option<r#TextRange>,__SdfBytes,) { (self.0.r#source,self.0.r#start,self.0.r#end,self.0.r#text,self.0.r#bytes,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (::std::string::String,::core::primitive::u64,::core::primitive::u64,::core::option::Option<r#TextRange>,__SdfBytes,)) -> Self { Self(__sdf_record_fields_99 { r#source: fields.0,r#start: fields.1,r#end: fields.2,r#text: fields.3,r#bytes: fields.4, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&::std::string::String,&::core::primitive::u64,&::core::primitive::u64,&::core::option::Option<r#TextRange>,&__SdfBytes,) { (&self.0.r#source,&self.0.r#start,&self.0.r#end,&self.0.r#text,&self.0.r#bytes,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_105 {
pub r#artifact: ::std::string::String,
pub r#revision: ::std::string::String,
pub r#element: ::std::string::String,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#ElementRef(__sdf_record_fields_105);
impl ::core::ops::Deref for r#ElementRef { type Target = __sdf_record_fields_105; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#ElementRef {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (::std::string::String,::std::string::String,::std::string::String,) { (self.0.r#artifact,self.0.r#revision,self.0.r#element,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (::std::string::String,::std::string::String,::std::string::String,)) -> Self { Self(__sdf_record_fields_105 { r#artifact: fields.0,r#revision: fields.1,r#element: fields.2, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&::std::string::String,&::std::string::String,&::std::string::String,) { (&self.0.r#artifact,&self.0.r#revision,&self.0.r#element,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_109 {
pub r#role: ::std::string::String,
pub r#parent: r#ElementRef,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#Relation(__sdf_record_fields_109);
impl ::core::ops::Deref for r#Relation { type Target = __sdf_record_fields_109; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#Relation {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (::std::string::String,r#ElementRef,) { (self.0.r#role,self.0.r#parent,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (::std::string::String,r#ElementRef,)) -> Self { Self(__sdf_record_fields_109 { r#role: fields.0,r#parent: fields.1, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&::std::string::String,&r#ElementRef,) { (&self.0.r#role,&self.0.r#parent,) }
}
#[doc(hidden)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone)]
pub struct __sdf_record_fields_112 {
pub r#element: r#ElementRef,
pub r#kind: ::std::string::String,
pub r#locations: ::std::vec::Vec<r#Location>,
pub r#relations: ::std::vec::Vec<r#Relation>,
}
#[repr(transparent)]
#[derive(Clone)]
pub struct r#Entry(__sdf_record_fields_112);
impl ::core::ops::Deref for r#Entry { type Target = __sdf_record_fields_112; fn deref(&self) -> &Self::Target { &self.0 } }
impl r#Entry {
#[doc(hidden)]
pub fn __sdf_into_native_record_fields(self) -> (r#ElementRef,::std::string::String,::std::vec::Vec<r#Location>,::std::vec::Vec<r#Relation>,) { (self.0.r#element,self.0.r#kind,self.0.r#locations,self.0.r#relations,) }
#[doc(hidden)]
pub fn __sdf_from_native_record_fields(fields: (r#ElementRef,::std::string::String,::std::vec::Vec<r#Location>,::std::vec::Vec<r#Relation>,)) -> Self { Self(__sdf_record_fields_112 { r#element: fields.0,r#kind: fields.1,r#locations: fields.2,r#relations: fields.3, }) }
#[doc(hidden)]
pub fn __sdf_borrow_native_record_fields(&mut self) -> (&r#ElementRef,&::std::string::String,&::std::vec::Vec<r#Location>,&::std::vec::Vec<r#Relation>,) { (&self.0.r#element,&self.0.r#kind,&self.0.r#locations,&self.0.r#relations,) }
}
#[cfg(not(panic = "unwind"))] compile_error!("Rust profile requires panic=unwind");

fn __sdf_f32(value: f32) -> f32 {
    if value.is_nan() { f32::from_bits(0x7fc00000) } else { value }
}
fn __sdf_f64(value: f64) -> f64 {
    if value.is_nan() { f64::from_bits(0x7ff8000000000000) } else { value }
}
fn __sdf_float_negative(value: f64) -> bool { !value.is_nan() && value.is_sign_negative() }
fn __sdf_float_to_integer(value: f64, lower: f64, upper: f64) -> f64 {
    let truncated = value.trunc();
    assert!(truncated >= lower && truncated < upper, "floating conversion out of range");
    truncated
}

pub use ::chirp_retained_bytes::RetainedBytes as __SdfBytes;
fn __sdf_bytes_from_vec(value: Vec<u8>) -> __SdfBytes {
    __SdfBytes::from_vec(value)
}
fn __sdf_bytes_from_array<const N: usize>(value: [u8; N]) -> __SdfBytes {
    __sdf_bytes_from_vec(Vec::from(value))
}
fn __sdf_bytes_into_vec(value: __SdfBytes) -> Vec<u8> { value.into_vec() }
fn __sdf_bytes_slice(value: __SdfBytes, offset: u64, length: u64) -> __SdfBytes {
    value.slice(offset, length)
}pub struct SdfOwner<T> {
    value: Option<T>,
    release: fn(T),
}
impl<T> ::core::fmt::Debug for SdfOwner<T> {
    fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        formatter.write_str("SdfOwner")
    }
}
impl<T> SdfOwner<T> {
    pub fn new(value: T, release: fn(T)) -> Self { Self { value: Some(value), release } }
    #[allow(dead_code)]
    pub fn take(mut self) -> T { self.value.take().expect("SDF moved owner") }
}
impl<T> Drop for SdfOwner<T> {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() { (self.release)(value); }
    }
}
impl<T> ::std::ops::Deref for SdfOwner<T> {
    type Target = T;
    fn deref(&self) -> &T { self.value.as_ref().expect("SDF moved owner") }
}
impl<T> ::std::ops::DerefMut for SdfOwner<T> {
    fn deref_mut(&mut self) -> &mut T { self.value.as_mut().expect("SDF moved owner") }
}
impl SdfOwner<Vec<u8>> {
    #[allow(dead_code)]
    pub fn from_vec(value: Vec<u8>) -> Self { Self::with_release(value, drop) }
    pub fn with_release(value: Vec<u8>, release: fn(Vec<u8>)) -> Self { Self::new(value, release) }
    #[allow(dead_code)]
    pub fn into_vec(self) -> Vec<u8> { self.take() }
    pub fn allocate(length: u64, limit: u64) -> Self {
        assert!(length <= limit, "byte allocation limit exceeded");
        let length = usize::try_from(length).expect("byte allocation size");
        let mut storage = Vec::new();
        storage.try_reserve_exact(length).expect("byte allocation");
        storage.resize(length, 0);
        Self::from_vec(storage)
    }
}
#[allow(dead_code)]
pub type ByteStorageOwner = SdfOwner<Vec<u8>>;

#[allow(dead_code)]
pub struct SdfResourceOwner<T> {
    cell: ::std::rc::Rc<::std::cell::RefCell<Option<T>>>,
    release: fn(T),
}
impl<T> ::core::fmt::Debug for SdfResourceOwner<T> {
    fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        formatter.write_str("SdfOwner")
    }
}
#[allow(dead_code)]
impl<T> SdfResourceOwner<T> {
    pub fn new(value: T, release: fn(T)) -> Self {
        Self { cell: ::std::rc::Rc::new(::std::cell::RefCell::new(Some(value))), release }
    }
    pub fn take(self) -> T {
        let value = self.cell.borrow_mut().take().expect("SDF moved owner");
        value
    }
    pub fn view(&self, exclusive: bool) -> SdfResourceView<'static, T> {
        SdfResourceView { cell: self.cell.clone(), exclusive, lifetime: ::core::marker::PhantomData }
    }
}
impl<T> Drop for SdfResourceOwner<T> {
    fn drop(&mut self) {
        let value = self.cell.borrow_mut().take();
        if let Some(value) = value { (self.release)(value); }
    }
}
#[allow(dead_code)]
pub struct SdfResourceView<'a, T> {
    cell: ::std::rc::Rc<::std::cell::RefCell<Option<T>>>,
    exclusive: bool,
    lifetime: ::core::marker::PhantomData<&'a ()>,
}
impl<T> Clone for SdfResourceView<'_, T> {
    fn clone(&self) -> Self {
        Self { cell: self.cell.clone(), exclusive: self.exclusive, lifetime: self.lifetime }
    }
}
#[allow(dead_code)]
impl<T> SdfResourceView<'_, T> {
    pub fn view(&self, exclusive: bool) -> Self {
        assert!(!exclusive || self.exclusive, "SDF shared loan");
        let mut view = self.clone();
        view.exclusive = exclusive;
        view
    }
    pub fn with_shared<R>(&self, body: impl FnOnce(&T) -> R) -> R {
        let value = self.cell.borrow();
        body(value.as_ref().expect("SDF moved owner"))
    }
    pub fn with_exclusive<R>(&self, body: impl FnOnce(&mut T) -> R) -> R {
        assert!(self.exclusive, "SDF shared loan");
        let mut value = self.cell.borrow_mut();
        body(value.as_mut().expect("SDF moved owner"))
    }
}use self::SdfOwner as __SdfOwner;
fn __sdf_bytes_range(total: usize, offset: u64, length: u64) -> ::std::ops::Range<usize> {
    let offset = usize::try_from(offset).expect("byte slice out of range");
    let length = usize::try_from(length).expect("byte slice out of range");
    assert!(offset <= total && length <= total - offset, "byte slice out of range");
    offset..offset + length
}
#[allow(dead_code)]
fn __sdf_bytes_len(value: __SdfBytes) -> u64 { value.len() as u64 }
#[allow(dead_code)]
fn __sdf_bytes_read(value: __SdfBytes, index: u64) -> u8 {
    value[usize::try_from(index).expect("byte index out of range")]
}
#[allow(dead_code)]
fn __sdf_bytes_concat(left: __SdfBytes, right: __SdfBytes) -> __SdfBytes {
    __sdf_bytes_concat_buffer(left, &right)
}
#[allow(dead_code)]
fn __sdf_bytes_concat_buffer(left: __SdfBytes, right: &[u8]) -> __SdfBytes {
    let mut value = Vec::with_capacity((&*left).len().checked_add(right.len()).expect("byte length overflow"));
    value.extend_from_slice(&left);
    value.extend_from_slice(right);
    __sdf_bytes_from_vec(value)
}
#[allow(dead_code)]
fn __sdf_bytes_copy(value: __SdfBytes) -> __SdfBytes { __sdf_bytes_from_vec(value.to_vec()) }
#[allow(dead_code)]
fn __sdf_bytes_equal(left: __SdfBytes, right: __SdfBytes) -> bool { *left == *right }
#[allow(dead_code)]
fn __sdf_bytes_allocate(length: u64) -> __SdfOwner<Vec<u8>> {
    __SdfOwner::allocate(length, __SDF_MAX_SEQUENCE_BYTES)
}
#[allow(dead_code)]
fn __sdf_bytes_buffer_len(value: &[u8]) -> u64 { value.len() as u64 }
#[allow(dead_code)]
fn __sdf_bytes_buffer_read(index: u64, value: &[u8]) -> u8 {
    value[usize::try_from(index).expect("byte index out of range")]
}
#[allow(dead_code)]
fn __sdf_bytes_subrange(offset: u64, length: u64, parent: ::std::ops::Range<usize>) -> ::std::ops::Range<usize> {
    let range = __sdf_bytes_range(parent.len(), offset, length);
    parent.start + range.start..parent.start + range.end
}
#[allow(dead_code)]
enum __SdfByteLoan<'a> { Shared(&'a [u8]), Exclusive(&'a mut [u8]) }
#[allow(dead_code)]
impl<'a> __SdfByteLoan<'a> {
    fn shared(self) -> &'a [u8] {
        match self { Self::Shared(view) => view, Self::Exclusive(view) => view }
    }
    fn exclusive(self) -> &'a mut [u8] {
        match self { Self::Exclusive(view) => view, Self::Shared(_) => unreachable!("shared byte loan") }
    }
}
#[allow(dead_code)]
fn __sdf_bytes_loans<const N: usize>(
    requests: [(::std::ops::Range<usize>, bool); N], mut rest: &mut [u8],
) -> [__SdfByteLoan<'_>; N] {
    let mut order: [usize; N] = ::std::array::from_fn(|i| i);
    order.sort_unstable_by_key(|&i| (requests[i].0.len() != 0, requests[i].0.start, requests[i].0.end));
    let mut views: [Option<__SdfByteLoan<'_>>; N] = ::std::array::from_fn(|_| None);
    let mut consumed = 0;
    let mut cursor = 0;
    while cursor < N {
        let first = cursor;
        let i = order[cursor];
        let (range, exclusive) = &requests[i];
        cursor += 1;
        if range.is_empty() {
            views[i] = Some(if *exclusive { __SdfByteLoan::Exclusive(&mut []) } else { __SdfByteLoan::Shared(&[]) });
            continue;
        }
        let start = range.start;
        let mut end = range.end;
        while cursor < N && requests[order[cursor]].0.start < end {
            let (next, writable) = &requests[order[cursor]];
            assert!(!exclusive && !writable, "overlapping native byte loans");
            end = end.max(next.end);
            cursor += 1;
        }
        let (_, tail) = rest.split_at_mut(start - consumed);
        let (region, tail) = tail.split_at_mut(end - start);
        rest = tail;
        consumed = end;
        if *exclusive {
            views[i] = Some(__SdfByteLoan::Exclusive(region));
        } else {
            let shared: &[u8] = region;
            for &j in &order[first..cursor] {
                let r = &requests[j].0;
                views[j] = Some(__SdfByteLoan::Shared(&shared[r.start - start..r.end - start]));
            }
        }
    }
    views.map(Option::unwrap)
}
#[allow(dead_code)]
fn __sdf_bytes_buffer_write(value: &mut [u8], index: u64, byte: u8) {
    value[usize::try_from(index).expect("byte index out of range")] = byte;
}

fn __sdf_maybe_equal<T>(left: ::core::option::Option<T>, right: ::core::option::Option<T>, same: impl FnOnce(T,T) -> bool) -> bool {
    match (left, right) {
        (::core::option::Option::Some(a), ::core::option::Option::Some(b)) => same(a,b),
        (::core::option::Option::None, ::core::option::Option::None) => true,
        _ => false,
    }
}
#[allow(dead_code)]
pub enum __SdfOutput<'a, T> {
    Slot(&'a mut Option<T>),
    Value(&'a mut T),
    #[doc(hidden)]
    Physical(&'a mut Option<T>, &'a dyn Fn() -> u64, &'a dyn Fn(u64), &'a dyn Fn(&T)),#[cfg(any())]
    #[doc(hidden)]
    Staged(&'a mut Option<T>, __SdfInitPosition<'a>),
}

#[allow(dead_code)]
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct __SdfInitPosition<'a> {
    order: &'a [::std::cell::Cell<usize>],
    index: usize,
    stamp: Option<(&'a ::std::cell::Cell<u64>, &'a ::std::cell::Cell<u64>)>,
}

#[allow(dead_code)]
fn __sdf_install_staged<T>(slot: &mut Option<T>, position: __SdfInitPosition<'_>, value: T) {
    let reserved = position.stamp.map(|(clock, stamp)| {
        let next = clock.get();
        clock.set(next.checked_add(1).expect("SDF object cleanup action order exhausted"));
        (stamp, next)
    });
    let previous = slot.take();
    drop(previous);
    *slot = Some(value);
    if let Some((stamp, next)) = reserved { stamp.set(next); }
    let at = position.order.iter().position(|slot| slot.get() == position.index)
        .expect("checked initialization slot");
    for i in at..position.order.len() - 1 { position.order[i].set(position.order[i + 1].get()); }
    position.order.last().expect("checked initialization scope").set(position.index);
}
impl<'a, T> From<&'a mut Option<T>> for __SdfOutput<'a, T> {
    fn from(slot: &'a mut Option<T>) -> Self { Self::Slot(slot) }
}
#[allow(dead_code)]
fn __sdf_install_physical<T>(
    slot: &mut Option<T>, reserve: &dyn Fn() -> u64, install: &dyn Fn(u64), validate: &dyn Fn(&T), value: T
) {
    validate(&value);
    let stamp = reserve();
    let previous = slot.replace(value);
    install(stamp);
    drop(previous);
}
#[allow(dead_code)]
impl<'a, T> __SdfOutput<'a, T> {
    pub fn slot(slot: &'a mut Option<T>) -> Self { Self::Slot(slot) }
    pub fn value(value: &'a mut T) -> Self { Self::Value(value) }
    pub fn with_native_slot<R>(self, call: impl FnOnce(&mut Option<T>) -> R) -> R {
        match self {
            Self::Slot(slot) => call(slot),
            Self::Physical(slot, reserve, install, validate) => {
                let mut pending = None;
                let result = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| call(&mut pending)));
                if let Some(value) = pending { __sdf_install_physical(slot, reserve, install, validate, value); }
                match result { Ok(value) => value, Err(panic) => ::std::panic::resume_unwind(panic) }
            }#[cfg(any())]
            Self::Staged(slot, position) => {
                let mut pending = None;
                let result = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| call(&mut pending)));
                if let Some(value) = pending { __sdf_install_staged(slot, position, value); }
                match result { Ok(value) => value, Err(panic) => ::std::panic::resume_unwind(panic) }
            }
            Self::Value(target) => {
                let mut slot = None;
                let result = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| call(&mut slot)));
                if let Some(value) = slot { *target = value; }
                match result { Ok(value) => value, Err(panic) => ::std::panic::resume_unwind(panic) }
            }
        }
    }
    pub fn with_projected_native_slot<U, R>(
        mut self, into_value: impl FnOnce(U) -> T, call: impl FnOnce(&mut Option<U>) -> R,
    ) -> R {
        let mut pending = None;
        let result = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| call(&mut pending)));
        if let Some(value) = pending { self.write(into_value(value)); }
        match result { Ok(value) => value, Err(panic) => ::std::panic::resume_unwind(panic) }
    }
    pub fn reborrow(&mut self) -> __SdfOutput<'_, T> {
        match self {
            Self::Slot(slot) => __SdfOutput::Slot(slot),
            Self::Value(value) => __SdfOutput::Value(value),
            Self::Physical(slot, reserve, install, validate) => __SdfOutput::Physical(slot, *reserve, *install, *validate),#[cfg(any())]
            Self::Staged(slot, position) => __SdfOutput::Staged(slot, *position),
        }
    }
    pub fn as_ref(&self) -> &T {
        self.get().expect("uninitialized output")
    }
    pub fn get(&self) -> Option<&T> {
        match self {
            Self::Slot(slot) | Self::Physical(slot, ..) => slot.as_ref(),#[cfg(any())]
            Self::Staged(slot, ..) => slot.as_ref(),
            Self::Value(value) => Some(value),
        }
    }
    pub fn as_mut(&mut self) -> &mut T {
        match self {
            Self::Slot(slot) | Self::Physical(slot, ..) => slot.as_mut().expect("uninitialized output"),#[cfg(any())]
            Self::Staged(slot, ..) => slot.as_mut().expect("uninitialized output"),
            Self::Value(value) => value,
        }
    }
    pub fn into_initialized(self) -> &'a mut T {
        match self {
            Self::Slot(slot) | Self::Physical(slot, ..) => slot.as_mut().expect("uninitialized output"),
            Self::Value(value) => value,#[cfg(any())]
            Self::Staged(slot, ..) => slot.as_mut().expect("uninitialized output"),
        }
    }
    pub fn write(&mut self, value: T) {
        match self {
            Self::Slot(slot) => **slot = Some(value),
            Self::Value(target) => **target = value,
            Self::Physical(slot, reserve, install, validate) => __sdf_install_physical(slot, *reserve, *install, *validate, value),#[cfg(any())]
            Self::Staged(slot, position) => __sdf_install_staged(slot, *position, value),
        }
    }
}
#[allow(dead_code)]
pub type OutputSlot<'a, T> = __SdfOutput<'a, T>;
fn __sdf_outcome_equal<T, E>(left: Result<T, E>, right: Result<T, E>,
    same_success: impl FnOnce(T,T) -> bool, same_failure: impl FnOnce(E,E) -> bool) -> bool {
    match (left, right) {
        (Ok(a), Ok(b)) => same_success(a,b),
        (Err(a), Err(b)) => same_failure(a,b),
        _ => false,
    }
}



const __SDF_MAX_SEQUENCE_ELEMENTS: u64 = 18446744073709551615u64;
const __SDF_MAX_SEQUENCE_BYTES: u64 = 18446744073709551615u64;
pub struct __SdfSequence<T> {
    items: ::std::sync::Arc<Vec<T>>,
    #[allow(dead_code)]
    snapshot: bool,
}
impl<T> Clone for __SdfSequence<T> {
    fn clone(&self) -> Self {
        Self { items: self.items.clone(), snapshot: true }
    }
}
impl<T> ::std::ops::Deref for __SdfSequence<T> {
    type Target = [T];
    fn deref(&self) -> &[T] { self.items.as_slice() }
}
impl<T> AsRef<[T]> for __SdfSequence<T> {
    fn as_ref(&self) -> &[T] { self.items.as_slice() }
}
impl<T: Clone> __SdfMutableSequence<T> for __SdfSequence<T> {
    fn projection_slice_mut(&mut self) -> &mut [T] {
        ::std::sync::Arc::make_mut(&mut self.items).as_mut_slice()
    }
}
fn __sdf_seq_from_vec<T>(items: Vec<T>) -> __SdfSequence<T> {
    __SdfSequence { items: ::std::sync::Arc::new(items), snapshot: false }
}
fn __sdf_seq_from_array<T, const N: usize>(items: [T; N]) -> __SdfSequence<T> {
    __sdf_seq_from_vec(Vec::from(items))
}
fn __sdf_seq_into_vec<T: Clone>(value: __SdfSequence<T>) -> Vec<T> {
    // A semantic Read still copies its payload even if the original has since dropped.
    if value.snapshot { return value.items.as_ref().clone(); }
    match ::std::sync::Arc::try_unwrap(value.items) {
        Ok(items) => items,
        Err(shared) => shared.as_ref().clone(),
    }
}trait __SdfMutableSequence<T> {
    fn projection_slice_mut(&mut self) -> &mut [T];
}
impl<T> __SdfMutableSequence<T> for Vec<T> {
    fn projection_slice_mut(&mut self) -> &mut [T] { self.as_mut_slice() }
}
fn __sdf_projection_slice_mut<T>(value: &mut impl __SdfMutableSequence<T>) -> &mut [T] {
    value.projection_slice_mut()
}
fn __sdf_seq_len<T>(items: impl AsRef<[T]>) -> u64 { items.as_ref().len() as u64 }
fn __sdf_seq_take_optional<T>(items: Vec<T>, index: u64) -> Option<T> {
    usize::try_from(index).ok().and_then(|i| items.into_iter().nth(i))
}
fn __sdf_seq_take<T>(items: Vec<T>, index: u64) -> T {
    __sdf_seq_take_optional(items, index).expect("SDF bounds")
}
fn __sdf_seq_read<T: Clone>(items: impl AsRef<[T]>, index: u64) -> T {
    __sdf_seq_optional(items, index).expect("SDF bounds")
}
fn __sdf_seq_optional<T: Clone>(items: impl AsRef<[T]>, index: u64) -> ::std::option::Option<T> {
    usize::try_from(index).ok().and_then(|i| items.as_ref().get(i)).cloned()
}
fn __sdf_seq_or_else<T: Clone>(items: impl AsRef<[T]>, index: u64, otherwise: impl FnOnce() -> T) -> T {
    __sdf_seq_optional(items, index).unwrap_or_else(otherwise)
}
// An abandoned affine generator releases its completed prefix in reverse order.
#[allow(dead_code)]
struct __SdfSequenceBuild<T>(Vec<T>);
#[allow(dead_code)]
impl<T> __SdfSequenceBuild<T> {
    fn push(&mut self, value: T) { self.0.push(value); }
    fn finish(mut self) -> Vec<T> { ::core::mem::take(&mut self.0) }
}
impl<T> Drop for __SdfSequenceBuild<T> {
    fn drop(&mut self) {
        while let Some(value) = self.0.pop() { drop(value); }
    }
}
fn __sdf_sequence_storage<T>(count: u64) -> (u64, Vec<T>) {
    assert!(count <= __SDF_MAX_SEQUENCE_ELEMENTS, "SDF sequence element limit");
    let count = usize::try_from(count).expect("SDF sequence count");
    let requested = count.checked_mul(::std::mem::size_of::<T>()).expect("SDF sequence allocation");
    assert!(u64::try_from(requested).is_ok_and(|bytes| bytes <= __SDF_MAX_SEQUENCE_BYTES), "SDF allocation limit");
    let mut items = Vec::new();
    items.try_reserve_exact(count).expect("SDF sequence allocation");
    (count as u64, items)
}
fn __sdf_seq_generate<T>(count: u64, mut element: impl FnMut(u64) -> T) -> __SdfSequence<T> {
    let (count, mut items) = __sdf_sequence_storage(count);
    for index in 0..count { items.push(element(index)); }
    __sdf_seq_from_vec(items)
}
fn __sdf_seq_equal<T: Clone>(left: impl AsRef<[T]>, right: impl AsRef<[T]>, mut same: impl FnMut(T, T) -> bool) -> bool {
    let (left, right) = (left.as_ref(), right.as_ref());
    left.len() == right.len() && left.iter().cloned().zip(right.iter().cloned()).all(|(a,b)| same(a,b))
}
#[allow(dead_code)]
struct __SdfRecordInit<'a, T, V> {
    target: &'a mut Option<T>,
    value: Option<V>,
    initialize: fn(T, V) -> T,
}
impl<T, V> Drop for __SdfRecordInit<'_, T, V> {
    fn drop(&mut self) {
        if let Some(replacement) = self.value.take() {
            let record = self.target.take().expect("initialized record slot");
            *self.target = Some((self.initialize)(record, replacement));
        }
    }
}
fn __sdf_projection_index(index: u64, length: usize) -> usize {
    let index = usize::try_from(index).expect("SDF bounds");
    assert!(index < length, "SDF bounds");
    index
}
fn __sdf_project_index<T>(values: &[T], index: u64) -> &T {
    &values[__sdf_projection_index(index, values.len())]
}
fn __sdf_project_index_mut<T>(values: &mut [T], index: u64) -> &mut T {
    let index = __sdf_projection_index(index, values.len());
    &mut values[index]
}
fn __sdf_object_projection_guards<'a, T, const N: usize>(
    slots: [&'a ::core::cell::RefCell<Option<T>>; N],
    requested: [bool; N],
) -> ([usize; N], [Option<::core::cell::Ref<'a, Option<T>>>; N], [Option<::core::cell::RefMut<'a, Option<T>>>; N]) {
    let leaders = ::core::array::from_fn(|index| {
        (0..index).find(|&earlier| ::core::ptr::eq(slots[earlier], slots[index])).unwrap_or(index)
    });
    let mut writable = [false; N];
    for (index, leader) in leaders.iter().copied().enumerate() {
        writable[leader] |= requested[index];
    }
    let shared = ::core::array::from_fn(|index| {
        (leaders[index] == index && !writable[index]).then(|| slots[index].borrow())
    });
    let exclusive = ::core::array::from_fn(|index| {
        (leaders[index] == index && writable[index]).then(|| slots[index].borrow_mut())
    });
    (leaders, shared, exclusive)
}
fn __sdf_projection_indices<const N: usize>(requests: [(bool, u64); N], length: usize) -> impl Iterator<Item = (u64, usize)> {
    let mut indices = requests.map(|(active, index)| active.then_some(index));
    indices.sort_unstable();
    let mut previous = None;
    indices.into_iter().flatten()
        .filter(move |index| previous.replace(*index) != Some(*index))
        .map(move |index| (index, __sdf_projection_index(index, length)))
}
fn __sdf_projection_select<T, const N: usize>(values: &[T], requests: [(bool, u64); N]) -> impl Iterator<Item = (u64, &T)> {
    __sdf_projection_indices(requests, values.len()).map(move |(key, index)| (key, &values[index]))
}
fn __sdf_projection_select_mut<T, const N: usize>(mut values: &mut [T], requests: [(bool, u64); N]) -> impl Iterator<Item = (u64, &mut T)> {
    let mut offset = 0;
    __sdf_projection_indices(requests, values.len()).map(move |(key, index)| {
        let (_, tail) = ::core::mem::take(&mut values).split_at_mut(index - offset);
        let (entry, rest) = tail.split_first_mut().expect("projected index out of range");
        values = rest;
        offset = index + 1;
        (key, entry)
    })
}

fn r#__sdf_nominal_equal_92(r#sdf_left: r#Position, r#sdf_right: r#Position) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).0.r#offset)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#offset))) && (::core::clone::Clone::clone(&((r#sdf_left).0.r#line)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#line))) && (::core::clone::Clone::clone(&((r#sdf_left).0.r#column)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#column)));
  }
fn r#__sdf_nominal_equal_96(r#sdf_left: r#TextRange, r#sdf_right: r#TextRange) -> ::core::primitive::bool {
    return true && __sdf_nominal_equal_92(::core::clone::Clone::clone(&((r#sdf_left).0.r#start)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#start))) && __sdf_nominal_equal_92(::core::clone::Clone::clone(&((r#sdf_left).0.r#end)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#end)));
  }
fn r#__sdf_nominal_equal_99(r#sdf_left: r#Location, r#sdf_right: r#Location) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).0.r#source)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#source))) && (::core::clone::Clone::clone(&((r#sdf_left).0.r#start)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#start))) && (::core::clone::Clone::clone(&((r#sdf_left).0.r#end)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#end))) && __sdf_maybe_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#text)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#text)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_96(__sdf_a_0, __sdf_b_0)
}) && __sdf_bytes_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#bytes)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#bytes)));
  }
fn r#__sdf_nominal_equal_105(r#sdf_left: r#ElementRef, r#sdf_right: r#ElementRef) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).0.r#artifact)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#artifact))) && (::core::clone::Clone::clone(&((r#sdf_left).0.r#revision)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#revision))) && (::core::clone::Clone::clone(&((r#sdf_left).0.r#element)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#element)));
  }
fn r#__sdf_nominal_equal_109(r#sdf_left: r#Relation, r#sdf_right: r#Relation) -> ::core::primitive::bool {
    return true && (::core::clone::Clone::clone(&((r#sdf_left).0.r#role)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#role))) && __sdf_nominal_equal_105(::core::clone::Clone::clone(&((r#sdf_left).0.r#parent)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#parent)));
  }
fn r#__sdf_nominal_equal_112(r#sdf_left: r#Entry, r#sdf_right: r#Entry) -> ::core::primitive::bool {
    return true && __sdf_nominal_equal_105(::core::clone::Clone::clone(&((r#sdf_left).0.r#element)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#element))) && (::core::clone::Clone::clone(&((r#sdf_left).0.r#kind)) == ::core::clone::Clone::clone(&((r#sdf_right).0.r#kind))) && __sdf_seq_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#locations)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#locations)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_99(__sdf_a_0, __sdf_b_0)
}) && __sdf_seq_equal(::core::clone::Clone::clone(&((r#sdf_left).0.r#relations)), ::core::clone::Clone::clone(&((r#sdf_right).0.r#relations)), |__sdf_a_0, __sdf_b_0| {
__sdf_nominal_equal_109(__sdf_a_0, __sdf_b_0)
});
  }
pub fn r#binary_location(r#__sdf_p_0: ::std::string::String, r#__sdf_p_1: __SdfBytes, r#__sdf_p_2: ::core::primitive::u64, r#__sdf_p_3: ::core::primitive::u64) -> ::core::result::Result<r#Location, ::std::string::String> {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_134 = ::core::clone::Clone::clone(&(r#__sdf_p_0));
    let r#__sdf_local_135 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_134) == ::core::convert::identity(r#__sdf_local_135))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Location, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-source-id")
})
};
} else {
{
    let _ = ();
()
}
}
}
};
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_136 = ::core::clone::Clone::clone(&(r#__sdf_p_2));
    let r#__sdf_local_137 = ::core::clone::Clone::clone(&(r#__sdf_p_3));
    let _ = ();
(::core::convert::identity(r#__sdf_local_136) > ::core::convert::identity(r#__sdf_local_137))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Location, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-range")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_138 = ::core::clone::Clone::clone(&(r#__sdf_p_3));
    let r#__sdf_local_139 = __sdf_bytes_len(::core::clone::Clone::clone(&(r#__sdf_p_1)));
    let _ = ();
(::core::convert::identity(r#__sdf_local_138) > ::core::convert::identity(r#__sdf_local_139))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Location, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-range")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
}
}
};
    return {
    let _ = ();
::core::result::Result::<r#Location, ::std::string::String>::Ok({
    let r#__sdf_local_142 = ::core::clone::Clone::clone(&(r#__sdf_p_0));
    let r#__sdf_local_143 = ::core::clone::Clone::clone(&(r#__sdf_p_2));
    let r#__sdf_local_144 = ::core::clone::Clone::clone(&(r#__sdf_p_3));
    let r#__sdf_local_145 = {
    let _ = ();
::core::option::Option::<r#TextRange>::None
};
    let r#__sdf_local_146 = __sdf_bytes_slice(::core::clone::Clone::clone(&(r#__sdf_p_1)), ::core::clone::Clone::clone(&(r#__sdf_p_2)), {
    let r#__sdf_local_140 = ::core::clone::Clone::clone(&(r#__sdf_p_3));
    let r#__sdf_local_141 = ::core::clone::Clone::clone(&(r#__sdf_p_2));
    let _ = ();
(::core::convert::identity(r#__sdf_local_140)).checked_sub(::core::convert::identity(r#__sdf_local_141)).expect("checked subtraction")
});
    let _ = ();
r#Location(__sdf_record_fields_99{r#source: ::core::convert::identity(r#__sdf_local_142), r#start: ::core::convert::identity(r#__sdf_local_143), r#end: ::core::convert::identity(r#__sdf_local_144), r#text: ::core::convert::identity(r#__sdf_local_145), r#bytes: ::core::convert::identity(r#__sdf_local_146)})
})
};
  }
pub fn r#text_position(r#__sdf_p_4: __SdfBytes, r#__sdf_p_5: ::core::primitive::u64) -> ::core::result::Result<r#Position, ::std::string::String> {
    let r#__sdf_local_6 = __sdf_bytes_len(::core::clone::Clone::clone(&(r#__sdf_p_4)));
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_147 = ::core::clone::Clone::clone(&(r#__sdf_p_5));
    let r#__sdf_local_148 = ::core::clone::Clone::clone(&(r#__sdf_local_6));
    let _ = ();
(::core::convert::identity(r#__sdf_local_147) > ::core::convert::identity(r#__sdf_local_148))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-range")
})
};
} else {
{
    let _ = ();
()
}
}
}
};
    #[allow(unused_mut)] let mut r#__sdf_local_7 = {
    let _ = ();
0u64
};
    #[allow(unused_mut)] let mut r#__sdf_local_8 = {
    let _ = ();
1u64
};
    #[allow(unused_mut)] let mut r#__sdf_local_9 = {
    let _ = ();
1u64
};
    #[allow(unused_mut)] let mut r#__sdf_local_10 = {
    let _ = ();
::core::option::Option::<r#Position>::None
};
    while {
    let _ = ();
{
if ({
    let r#__sdf_local_150 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let r#__sdf_local_151 = ::core::clone::Clone::clone(&(r#__sdf_local_6));
    let _ = ();
(::core::convert::identity(r#__sdf_local_150) < ::core::convert::identity(r#__sdf_local_151))
}) {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_152 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let r#__sdf_local_153 = ::core::clone::Clone::clone(&(r#__sdf_p_5));
    let _ = ();
(::core::convert::identity(r#__sdf_local_152) == ::core::convert::identity(r#__sdf_local_153))
}) {
    let _ = {
    let r#__sdf_local_157 = {
    let _ = ();
::core::option::Option::<r#Position>::Some({
    let r#__sdf_local_154 = ::core::clone::Clone::clone(&(r#__sdf_p_5));
    let r#__sdf_local_155 = ::core::clone::Clone::clone(&(r#__sdf_local_8));
    let r#__sdf_local_156 = ::core::clone::Clone::clone(&(r#__sdf_local_9));
    let _ = ();
r#Position(__sdf_record_fields_92{r#offset: ::core::convert::identity(r#__sdf_local_154), r#line: ::core::convert::identity(r#__sdf_local_155), r#column: ::core::convert::identity(r#__sdf_local_156)})
})
};
    let _ = ();
    r#__sdf_local_10 = ::core::convert::identity(r#__sdf_local_157);
::core::clone::Clone::clone(&(r#__sdf_local_10))
};
{
    let _ = ();
()
}
} else {
{
    let _ = ();
()
}
}
}
};
    let r#__sdf_local_11 = __sdf_bytes_read(::core::clone::Clone::clone(&(r#__sdf_p_4)), ::core::clone::Clone::clone(&(r#__sdf_local_7)));
    #[allow(unused_mut)] let mut r#__sdf_local_12 = {
    let _ = ();
1u64
};
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_158 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_159 = {
    let _ = ();
128i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_158) >= ::core::convert::identity(r#__sdf_local_159))
}) {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_160 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_161 = {
    let _ = ();
194i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_160) >= ::core::convert::identity(r#__sdf_local_161))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_162 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_163 = {
    let _ = ();
223i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_162) <= ::core::convert::identity(r#__sdf_local_163))
}) {
    let _ = {
    let r#__sdf_local_164 = {
    let _ = ();
2u64
};
    let _ = ();
    r#__sdf_local_12 = ::core::convert::identity(r#__sdf_local_164);
::core::clone::Clone::clone(&(r#__sdf_local_12))
};
{
    let _ = ();
()
}
} else {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_165 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_166 = {
    let _ = ();
224i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_165) >= ::core::convert::identity(r#__sdf_local_166))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_167 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_168 = {
    let _ = ();
239i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_167) <= ::core::convert::identity(r#__sdf_local_168))
}) {
    let _ = {
    let r#__sdf_local_169 = {
    let _ = ();
3u64
};
    let _ = ();
    r#__sdf_local_12 = ::core::convert::identity(r#__sdf_local_169);
::core::clone::Clone::clone(&(r#__sdf_local_12))
};
{
    let _ = ();
()
}
} else {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_170 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_171 = {
    let _ = ();
240i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_170) >= ::core::convert::identity(r#__sdf_local_171))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_172 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_173 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_172) <= ::core::convert::identity(r#__sdf_local_173))
}) {
    let _ = {
    let r#__sdf_local_174 = {
    let _ = ();
4u64
};
    let _ = ();
    r#__sdf_local_12 = ::core::convert::identity(r#__sdf_local_174);
::core::clone::Clone::clone(&(r#__sdf_local_12))
};
{
    let _ = ();
()
}
} else {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
}
}
}
} else {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
}
}
};
{
    let _ = ();
()
}
}
}
}
} else {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_175 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_176 = {
    let _ = ();
240i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_175) >= ::core::convert::identity(r#__sdf_local_176))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_177 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_178 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_177) <= ::core::convert::identity(r#__sdf_local_178))
}) {
    let _ = {
    let r#__sdf_local_179 = {
    let _ = ();
4u64
};
    let _ = ();
    r#__sdf_local_12 = ::core::convert::identity(r#__sdf_local_179);
::core::clone::Clone::clone(&(r#__sdf_local_12))
};
{
    let _ = ();
()
}
} else {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
}
}
}
} else {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
}
}
};
{
    let _ = ();
()
}
}
}
};
{
    let _ = ();
()
}
}
}
}
} else {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_180 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_181 = {
    let _ = ();
224i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_180) >= ::core::convert::identity(r#__sdf_local_181))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_182 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_183 = {
    let _ = ();
239i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_182) <= ::core::convert::identity(r#__sdf_local_183))
}) {
    let _ = {
    let r#__sdf_local_184 = {
    let _ = ();
3u64
};
    let _ = ();
    r#__sdf_local_12 = ::core::convert::identity(r#__sdf_local_184);
::core::clone::Clone::clone(&(r#__sdf_local_12))
};
{
    let _ = ();
()
}
} else {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_185 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_186 = {
    let _ = ();
240i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_185) >= ::core::convert::identity(r#__sdf_local_186))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_187 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_188 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_187) <= ::core::convert::identity(r#__sdf_local_188))
}) {
    let _ = {
    let r#__sdf_local_189 = {
    let _ = ();
4u64
};
    let _ = ();
    r#__sdf_local_12 = ::core::convert::identity(r#__sdf_local_189);
::core::clone::Clone::clone(&(r#__sdf_local_12))
};
{
    let _ = ();
()
}
} else {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
}
}
}
} else {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
}
}
};
{
    let _ = ();
()
}
}
}
}
} else {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_190 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_191 = {
    let _ = ();
240i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_190) >= ::core::convert::identity(r#__sdf_local_191))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_192 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_193 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_192) <= ::core::convert::identity(r#__sdf_local_193))
}) {
    let _ = {
    let r#__sdf_local_194 = {
    let _ = ();
4u64
};
    let _ = ();
    r#__sdf_local_12 = ::core::convert::identity(r#__sdf_local_194);
::core::clone::Clone::clone(&(r#__sdf_local_12))
};
{
    let _ = ();
()
}
} else {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
}
}
}
} else {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
}
}
};
{
    let _ = ();
()
}
}
}
};
{
    let _ = ();
()
}
}
}
};
{
    let _ = ();
()
}
} else {
{
    let _ = ();
()
}
}
}
};
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_197 = ::core::clone::Clone::clone(&(r#__sdf_local_12));
    let r#__sdf_local_198 = {
    let r#__sdf_local_195 = ::core::clone::Clone::clone(&(r#__sdf_local_6));
    let r#__sdf_local_196 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let _ = ();
(::core::convert::identity(r#__sdf_local_195)).checked_sub(::core::convert::identity(r#__sdf_local_196)).expect("checked subtraction")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_197) > ::core::convert::identity(r#__sdf_local_198))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
()
}
}
}
};
    {
    #[allow(unused_mut)] let mut r#__sdf_local_13 = {
    let _ = ();
1u64
};
    while {
    let r#__sdf_local_200 = ::core::clone::Clone::clone(&(r#__sdf_local_13));
    let r#__sdf_local_201 = ::core::clone::Clone::clone(&(r#__sdf_local_12));
    let _ = ();
(::core::convert::identity(r#__sdf_local_200) < ::core::convert::identity(r#__sdf_local_201))
} {
    let r#__sdf_local_14 = __sdf_bytes_read(::core::clone::Clone::clone(&(r#__sdf_p_4)), {
    let r#__sdf_local_202 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let r#__sdf_local_203 = ::core::clone::Clone::clone(&(r#__sdf_local_13));
    let _ = ();
(::core::convert::identity(r#__sdf_local_202)).checked_add(::core::convert::identity(r#__sdf_local_203)).expect("checked addition")
});
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_204 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_205 = {
    let _ = ();
128i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_204) < ::core::convert::identity(r#__sdf_local_205))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_206 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_207 = {
    let _ = ();
191i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_206) > ::core::convert::identity(r#__sdf_local_207))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
}
}
};
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_208 = ::core::clone::Clone::clone(&(r#__sdf_local_13));
    let r#__sdf_local_209 = ::core::primitive::u64::try_from({
    let _ = ();
1i32
}).expect("integer conversion out of range");
    let _ = ();
(::core::convert::identity(r#__sdf_local_208) == ::core::convert::identity(r#__sdf_local_209))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_210 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_211 = {
    let _ = ();
224i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_210) == ::core::convert::identity(r#__sdf_local_211))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_212 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_213 = {
    let _ = ();
160i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_212) < ::core::convert::identity(r#__sdf_local_213))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_214 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_215 = {
    let _ = ();
237i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_214) == ::core::convert::identity(r#__sdf_local_215))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_216 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_217 = {
    let _ = ();
159i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_216) > ::core::convert::identity(r#__sdf_local_217))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_218 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_219 = {
    let _ = ();
240i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_218) == ::core::convert::identity(r#__sdf_local_219))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_220 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_221 = {
    let _ = ();
144i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_220) < ::core::convert::identity(r#__sdf_local_221))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_222 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_223 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_222) == ::core::convert::identity(r#__sdf_local_223))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_224 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_225 = {
    let _ = ();
143i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_224) > ::core::convert::identity(r#__sdf_local_225))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
} else {
{
    let _ = ();
()
}
}
}
}
}
}
}
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_226 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_227 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_226) == ::core::convert::identity(r#__sdf_local_227))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_228 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_229 = {
    let _ = ();
143i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_228) > ::core::convert::identity(r#__sdf_local_229))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
} else {
{
    let _ = ();
()
}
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
    let _ = ();
{
if ({
    let r#__sdf_local_230 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_231 = {
    let _ = ();
240i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_230) == ::core::convert::identity(r#__sdf_local_231))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_232 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_233 = {
    let _ = ();
144i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_232) < ::core::convert::identity(r#__sdf_local_233))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_234 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_235 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_234) == ::core::convert::identity(r#__sdf_local_235))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_236 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_237 = {
    let _ = ();
143i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_236) > ::core::convert::identity(r#__sdf_local_237))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
} else {
{
    let _ = ();
()
}
}
}
}
}
}
}
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_238 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_239 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_238) == ::core::convert::identity(r#__sdf_local_239))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_240 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_241 = {
    let _ = ();
143i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_240) > ::core::convert::identity(r#__sdf_local_241))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
} else {
{
    let _ = ();
()
}
}
}
}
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
    let _ = ();
{
if ({
    let r#__sdf_local_242 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_243 = {
    let _ = ();
237i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_242) == ::core::convert::identity(r#__sdf_local_243))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_244 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_245 = {
    let _ = ();
159i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_244) > ::core::convert::identity(r#__sdf_local_245))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_246 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_247 = {
    let _ = ();
240i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_246) == ::core::convert::identity(r#__sdf_local_247))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_248 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_249 = {
    let _ = ();
144i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_248) < ::core::convert::identity(r#__sdf_local_249))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_250 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_251 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_250) == ::core::convert::identity(r#__sdf_local_251))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_252 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_253 = {
    let _ = ();
143i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_252) > ::core::convert::identity(r#__sdf_local_253))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
} else {
{
    let _ = ();
()
}
}
}
}
}
}
}
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_254 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_255 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_254) == ::core::convert::identity(r#__sdf_local_255))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_256 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_257 = {
    let _ = ();
143i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_256) > ::core::convert::identity(r#__sdf_local_257))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
} else {
{
    let _ = ();
()
}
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
    let _ = ();
{
if ({
    let r#__sdf_local_258 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_259 = {
    let _ = ();
240i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_258) == ::core::convert::identity(r#__sdf_local_259))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_260 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_261 = {
    let _ = ();
144i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_260) < ::core::convert::identity(r#__sdf_local_261))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_262 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_263 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_262) == ::core::convert::identity(r#__sdf_local_263))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_264 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_265 = {
    let _ = ();
143i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_264) > ::core::convert::identity(r#__sdf_local_265))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
} else {
{
    let _ = ();
()
}
}
}
}
}
}
}
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_266 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_267 = {
    let _ = ();
244i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_266) == ::core::convert::identity(r#__sdf_local_267))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_268 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_14))).expect("integer conversion out of range");
    let r#__sdf_local_269 = {
    let _ = ();
143i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_268) > ::core::convert::identity(r#__sdf_local_269))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-utf8")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
} else {
{
    let _ = ();
()
}
}
}
}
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
    let _ = ();
()
}
}
}
};
    r#__sdf_local_13 = (r#__sdf_local_13).checked_add(1u64).expect("SDF counter step");
    }
    }
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_270 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_271 = {
    let _ = ();
13i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_270) == ::core::convert::identity(r#__sdf_local_271))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_274 = {
    let r#__sdf_local_272 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let r#__sdf_local_273 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_272)).checked_add(::core::convert::identity(r#__sdf_local_273)).expect("checked addition")
};
    let r#__sdf_local_275 = ::core::clone::Clone::clone(&(r#__sdf_local_6));
    let _ = ();
(::core::convert::identity(r#__sdf_local_274) < ::core::convert::identity(r#__sdf_local_275))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_278 = ::core::primitive::i32::try_from(__sdf_bytes_read(::core::clone::Clone::clone(&(r#__sdf_p_4)), {
    let r#__sdf_local_276 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let r#__sdf_local_277 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_276)).checked_add(::core::convert::identity(r#__sdf_local_277)).expect("checked addition")
})).expect("integer conversion out of range");
    let r#__sdf_local_279 = {
    let _ = ();
10i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_278) == ::core::convert::identity(r#__sdf_local_279))
}) {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_282 = ::core::clone::Clone::clone(&(r#__sdf_p_5));
    let r#__sdf_local_283 = {
    let r#__sdf_local_280 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let r#__sdf_local_281 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_280)).checked_add(::core::convert::identity(r#__sdf_local_281)).expect("checked addition")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_282) == ::core::convert::identity(r#__sdf_local_283))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("crlf-interior")
})
};
} else {
{
    let _ = ();
()
}
}
}
};
    let _ = {
    let r#__sdf_local_286 = {
    let r#__sdf_local_284 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let r#__sdf_local_285 = {
    let _ = ();
2u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_284)).checked_add(::core::convert::identity(r#__sdf_local_285)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_7 = ::core::convert::identity(r#__sdf_local_286);
::core::clone::Clone::clone(&(r#__sdf_local_7))
};
    let _ = {
    let r#__sdf_local_289 = {
    let r#__sdf_local_287 = ::core::clone::Clone::clone(&(r#__sdf_local_8));
    let r#__sdf_local_288 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_287)).checked_add(::core::convert::identity(r#__sdf_local_288)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_8 = ::core::convert::identity(r#__sdf_local_289);
::core::clone::Clone::clone(&(r#__sdf_local_8))
};
    let _ = {
    let r#__sdf_local_290 = {
    let _ = ();
1u64
};
    let _ = ();
    r#__sdf_local_9 = ::core::convert::identity(r#__sdf_local_290);
::core::clone::Clone::clone(&(r#__sdf_local_9))
};
{
    let _ = ();
()
}
} else {
    let _ = {
    let r#__sdf_local_293 = {
    let r#__sdf_local_291 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let r#__sdf_local_292 = ::core::clone::Clone::clone(&(r#__sdf_local_12));
    let _ = ();
(::core::convert::identity(r#__sdf_local_291)).checked_add(::core::convert::identity(r#__sdf_local_292)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_7 = ::core::convert::identity(r#__sdf_local_293);
::core::clone::Clone::clone(&(r#__sdf_local_7))
};
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_294 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_295 = {
    let _ = ();
10i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_294) == ::core::convert::identity(r#__sdf_local_295))
}) {
    let _ = {
    let r#__sdf_local_298 = {
    let r#__sdf_local_296 = ::core::clone::Clone::clone(&(r#__sdf_local_8));
    let r#__sdf_local_297 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_296)).checked_add(::core::convert::identity(r#__sdf_local_297)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_8 = ::core::convert::identity(r#__sdf_local_298);
::core::clone::Clone::clone(&(r#__sdf_local_8))
};
    let _ = {
    let r#__sdf_local_299 = {
    let _ = ();
1u64
};
    let _ = ();
    r#__sdf_local_9 = ::core::convert::identity(r#__sdf_local_299);
::core::clone::Clone::clone(&(r#__sdf_local_9))
};
{
    let _ = ();
()
}
} else {
    let _ = {
    let r#__sdf_local_302 = {
    let r#__sdf_local_300 = ::core::clone::Clone::clone(&(r#__sdf_local_9));
    let r#__sdf_local_301 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_300)).checked_add(::core::convert::identity(r#__sdf_local_301)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_9 = ::core::convert::identity(r#__sdf_local_302);
::core::clone::Clone::clone(&(r#__sdf_local_9))
};
{
    let _ = ();
()
}
}
}
};
{
    let _ = ();
()
}
}
}
}
} else {
    let _ = {
    let r#__sdf_local_305 = {
    let r#__sdf_local_303 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let r#__sdf_local_304 = ::core::clone::Clone::clone(&(r#__sdf_local_12));
    let _ = ();
(::core::convert::identity(r#__sdf_local_303)).checked_add(::core::convert::identity(r#__sdf_local_304)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_7 = ::core::convert::identity(r#__sdf_local_305);
::core::clone::Clone::clone(&(r#__sdf_local_7))
};
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_306 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_307 = {
    let _ = ();
10i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_306) == ::core::convert::identity(r#__sdf_local_307))
}) {
    let _ = {
    let r#__sdf_local_310 = {
    let r#__sdf_local_308 = ::core::clone::Clone::clone(&(r#__sdf_local_8));
    let r#__sdf_local_309 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_308)).checked_add(::core::convert::identity(r#__sdf_local_309)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_8 = ::core::convert::identity(r#__sdf_local_310);
::core::clone::Clone::clone(&(r#__sdf_local_8))
};
    let _ = {
    let r#__sdf_local_311 = {
    let _ = ();
1u64
};
    let _ = ();
    r#__sdf_local_9 = ::core::convert::identity(r#__sdf_local_311);
::core::clone::Clone::clone(&(r#__sdf_local_9))
};
{
    let _ = ();
()
}
} else {
    let _ = {
    let r#__sdf_local_314 = {
    let r#__sdf_local_312 = ::core::clone::Clone::clone(&(r#__sdf_local_9));
    let r#__sdf_local_313 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_312)).checked_add(::core::convert::identity(r#__sdf_local_313)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_9 = ::core::convert::identity(r#__sdf_local_314);
::core::clone::Clone::clone(&(r#__sdf_local_9))
};
{
    let _ = ();
()
}
}
}
};
{
    let _ = ();
()
}
}
}
}
} else {
    let _ = {
    let r#__sdf_local_317 = {
    let r#__sdf_local_315 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let r#__sdf_local_316 = ::core::clone::Clone::clone(&(r#__sdf_local_12));
    let _ = ();
(::core::convert::identity(r#__sdf_local_315)).checked_add(::core::convert::identity(r#__sdf_local_316)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_7 = ::core::convert::identity(r#__sdf_local_317);
::core::clone::Clone::clone(&(r#__sdf_local_7))
};
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_318 = ::core::primitive::i32::try_from(::core::clone::Clone::clone(&(r#__sdf_local_11))).expect("integer conversion out of range");
    let r#__sdf_local_319 = {
    let _ = ();
10i32
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_318) == ::core::convert::identity(r#__sdf_local_319))
}) {
    let _ = {
    let r#__sdf_local_322 = {
    let r#__sdf_local_320 = ::core::clone::Clone::clone(&(r#__sdf_local_8));
    let r#__sdf_local_321 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_320)).checked_add(::core::convert::identity(r#__sdf_local_321)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_8 = ::core::convert::identity(r#__sdf_local_322);
::core::clone::Clone::clone(&(r#__sdf_local_8))
};
    let _ = {
    let r#__sdf_local_323 = {
    let _ = ();
1u64
};
    let _ = ();
    r#__sdf_local_9 = ::core::convert::identity(r#__sdf_local_323);
::core::clone::Clone::clone(&(r#__sdf_local_9))
};
{
    let _ = ();
()
}
} else {
    let _ = {
    let r#__sdf_local_326 = {
    let r#__sdf_local_324 = ::core::clone::Clone::clone(&(r#__sdf_local_9));
    let r#__sdf_local_325 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_324)).checked_add(::core::convert::identity(r#__sdf_local_325)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_9 = ::core::convert::identity(r#__sdf_local_326);
::core::clone::Clone::clone(&(r#__sdf_local_9))
};
{
    let _ = ();
()
}
}
}
};
{
    let _ = ();
()
}
}
}
};
{
    let _ = ();
true
}
} else {
{
    let _ = ();
false
}
}
}
} {
    }
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_327 = ::core::clone::Clone::clone(&(r#__sdf_local_7));
    let r#__sdf_local_328 = ::core::clone::Clone::clone(&(r#__sdf_p_5));
    let _ = ();
(::core::convert::identity(r#__sdf_local_327) == ::core::convert::identity(r#__sdf_local_328))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Ok({
    let r#__sdf_local_329 = ::core::clone::Clone::clone(&(r#__sdf_p_5));
    let r#__sdf_local_330 = ::core::clone::Clone::clone(&(r#__sdf_local_8));
    let r#__sdf_local_331 = ::core::clone::Clone::clone(&(r#__sdf_local_9));
    let _ = ();
r#Position(__sdf_record_fields_92{r#offset: ::core::convert::identity(r#__sdf_local_329), r#line: ::core::convert::identity(r#__sdf_local_330), r#column: ::core::convert::identity(r#__sdf_local_331)})
})
};
} else {
{
    let _ = ();
()
}
}
}
};
(match &(::core::clone::Clone::clone(&(r#__sdf_local_10))) {
::core::option::Option::Some(__sdf_payload) => {
    let r#__sdf_local_15 = ::core::clone::Clone::clone(__sdf_payload);
    {
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Ok(::core::clone::Clone::clone(&(r#__sdf_local_15)))
};
    }
},
::core::option::Option::None => {
    {
    }
    return {
    let _ = ();
::core::result::Result::<r#Position, ::std::string::String>::Err({
    let _ = ();
String::from("utf8-boundary")
})
};
},
})
  }
pub fn r#text_location(r#__sdf_p_16: ::std::string::String, r#__sdf_p_17: __SdfBytes, r#__sdf_p_18: ::core::primitive::u64, r#__sdf_p_19: ::core::primitive::u64) -> ::core::result::Result<r#Location, ::std::string::String> {
    let r#__sdf_local_22 = (match &(r#binary_location({
    let _ = ();
::core::convert::identity(r#__sdf_p_16)
}, ::core::clone::Clone::clone(&(r#__sdf_p_17)), ::core::clone::Clone::clone(&(r#__sdf_p_18)), ::core::clone::Clone::clone(&(r#__sdf_p_19)))) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_20 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_20))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_21 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<r#Location, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_21)))
};
},
});
    let r#__sdf_local_25 = (match &(r#text_position(::core::clone::Clone::clone(&(r#__sdf_p_17)), ::core::clone::Clone::clone(&(r#__sdf_p_18)))) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_23 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_23))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_24 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<r#Location, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_24)))
};
},
});
    let r#__sdf_local_28 = (match &(r#text_position({
    let _ = ();
::core::convert::identity(r#__sdf_p_17)
}, ::core::clone::Clone::clone(&(r#__sdf_p_19)))) {
::core::result::Result::Ok(__sdf_payload) => {
    let r#__sdf_local_26 = ::core::clone::Clone::clone(__sdf_payload);
::core::clone::Clone::clone(&(r#__sdf_local_26))
},
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_27 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<r#Location, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_27)))
};
},
});
    return {
    let _ = ();
::core::result::Result::<r#Location, ::std::string::String>::Ok({
    let r#__sdf_local_334 = ::core::clone::Clone::clone(&((r#__sdf_local_22).0.r#source));
    let r#__sdf_local_335 = ::core::clone::Clone::clone(&(r#__sdf_p_18));
    let r#__sdf_local_336 = ::core::clone::Clone::clone(&(r#__sdf_p_19));
    let r#__sdf_local_337 = {
    let _ = ();
::core::option::Option::<r#TextRange>::Some({
    let r#__sdf_local_332 = ::core::clone::Clone::clone(&(r#__sdf_local_25));
    let r#__sdf_local_333 = ::core::clone::Clone::clone(&(r#__sdf_local_28));
    let _ = ();
r#TextRange(__sdf_record_fields_96{r#start: ::core::convert::identity(r#__sdf_local_332), r#end: ::core::convert::identity(r#__sdf_local_333)})
})
};
    let r#__sdf_local_338 = ::core::clone::Clone::clone(&((r#__sdf_local_22).0.r#bytes));
    let _ = ();
r#Location(__sdf_record_fields_99{r#source: ::core::convert::identity(r#__sdf_local_334), r#start: ::core::convert::identity(r#__sdf_local_335), r#end: ::core::convert::identity(r#__sdf_local_336), r#text: ::core::convert::identity(r#__sdf_local_337), r#bytes: ::core::convert::identity(r#__sdf_local_338)})
})
};
  }
pub fn r#detach_location(r#__sdf_p_29: r#Location) -> r#Location {
    return {
    let r#__sdf_local_339 = ::core::clone::Clone::clone(&((r#__sdf_p_29).0.r#source));
    let r#__sdf_local_340 = ::core::clone::Clone::clone(&((r#__sdf_p_29).0.r#start));
    let r#__sdf_local_341 = ::core::clone::Clone::clone(&((r#__sdf_p_29).0.r#end));
    let r#__sdf_local_342 = ::core::clone::Clone::clone(&((r#__sdf_p_29).0.r#text));
    let r#__sdf_local_343 = __sdf_bytes_copy(::core::clone::Clone::clone(&((r#__sdf_p_29).0.r#bytes)));
    let _ = ();
r#Location(__sdf_record_fields_99{r#source: ::core::convert::identity(r#__sdf_local_339), r#start: ::core::convert::identity(r#__sdf_local_340), r#end: ::core::convert::identity(r#__sdf_local_341), r#text: ::core::convert::identity(r#__sdf_local_342), r#bytes: ::core::convert::identity(r#__sdf_local_343)})
};
  }
fn r#__sdf_fn_121(r#__sdf_p_30: &r#ElementRef) -> ::core::primitive::bool {
    return {
    let _ = ();
{
if ({
    let r#__sdf_local_344 = ::core::clone::Clone::clone(&(((*r#__sdf_p_30)).0.r#artifact));
    let r#__sdf_local_345 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_344) == ::core::convert::identity(r#__sdf_local_345))
}) {
{
    let _ = ();
true
}
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_346 = ::core::clone::Clone::clone(&(((*r#__sdf_p_30)).0.r#revision));
    let r#__sdf_local_347 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_346) == ::core::convert::identity(r#__sdf_local_347))
}) {
{
    let _ = ();
true
}
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_348 = ::core::clone::Clone::clone(&(((*r#__sdf_p_30)).0.r#element));
    let r#__sdf_local_349 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_348) == ::core::convert::identity(r#__sdf_local_349))
}) {
{
    let _ = ();
true
}
} else {
{
    let _ = ();
false
}
}
}
}
}
}
}
}
}
};
  }
fn r#__sdf_fn_122(r#__sdf_p_31: &r#ElementRef, r#__sdf_p_32: &r#ElementRef) -> ::core::primitive::bool {
    return {
    let _ = ();
{
if ({
    let r#__sdf_local_350 = ::core::clone::Clone::clone(&(((*r#__sdf_p_31)).0.r#artifact));
    let r#__sdf_local_351 = ::core::clone::Clone::clone(&(((*r#__sdf_p_32)).0.r#artifact));
    let _ = ();
(::core::convert::identity(r#__sdf_local_350) == ::core::convert::identity(r#__sdf_local_351))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_352 = ::core::clone::Clone::clone(&(((*r#__sdf_p_31)).0.r#revision));
    let r#__sdf_local_353 = ::core::clone::Clone::clone(&(((*r#__sdf_p_32)).0.r#revision));
    let _ = ();
(::core::convert::identity(r#__sdf_local_352) == ::core::convert::identity(r#__sdf_local_353))
}) {
{
    let _ = ();
{
if ({
    let r#__sdf_local_354 = ::core::clone::Clone::clone(&(((*r#__sdf_p_31)).0.r#element));
    let r#__sdf_local_355 = ::core::clone::Clone::clone(&(((*r#__sdf_p_32)).0.r#element));
    let _ = ();
(::core::convert::identity(r#__sdf_local_354) == ::core::convert::identity(r#__sdf_local_355))
}) {
{
    let _ = ();
true
}
} else {
{
    let _ = ();
false
}
}
}
}
} else {
{
    let _ = ();
false
}
}
}
}
} else {
{
    let _ = ();
false
}
}
}
};
  }
pub fn r#make_element_ref(r#__sdf_p_33: ::std::string::String, r#__sdf_p_34: ::std::string::String, r#__sdf_p_35: ::std::string::String) -> ::core::result::Result<r#ElementRef, ::std::string::String> {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_356 = ::core::clone::Clone::clone(&(r#__sdf_p_33));
    let r#__sdf_local_357 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_356) == ::core::convert::identity(r#__sdf_local_357))
}) {
    return {
    let _ = ();
::core::result::Result::<r#ElementRef, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_358 = ::core::clone::Clone::clone(&(r#__sdf_p_34));
    let r#__sdf_local_359 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_358) == ::core::convert::identity(r#__sdf_local_359))
}) {
    return {
    let _ = ();
::core::result::Result::<r#ElementRef, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_360 = ::core::clone::Clone::clone(&(r#__sdf_p_35));
    let r#__sdf_local_361 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_360) == ::core::convert::identity(r#__sdf_local_361))
}) {
    return {
    let _ = ();
::core::result::Result::<r#ElementRef, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
}
}
}
}
}
};
    return {
    let _ = ();
::core::result::Result::<r#ElementRef, ::std::string::String>::Ok({
    let r#__sdf_local_362 = ::core::clone::Clone::clone(&(r#__sdf_p_33));
    let r#__sdf_local_363 = ::core::clone::Clone::clone(&(r#__sdf_p_34));
    let r#__sdf_local_364 = ::core::clone::Clone::clone(&(r#__sdf_p_35));
    let _ = ();
r#ElementRef(__sdf_record_fields_105{r#artifact: ::core::convert::identity(r#__sdf_local_362), r#revision: ::core::convert::identity(r#__sdf_local_363), r#element: ::core::convert::identity(r#__sdf_local_364)})
})
};
  }
pub fn r#make_relation(r#__sdf_p_36: ::std::string::String, r#__sdf_p_37: r#ElementRef) -> ::core::result::Result<r#Relation, ::std::string::String> {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_365 = ::core::clone::Clone::clone(&(r#__sdf_p_36));
    let r#__sdf_local_366 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_365) == ::core::convert::identity(r#__sdf_local_366))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Relation, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_367 = ::core::clone::Clone::clone(&((r#__sdf_p_37).0.r#artifact));
    let r#__sdf_local_368 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_367) == ::core::convert::identity(r#__sdf_local_368))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Relation, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_369 = ::core::clone::Clone::clone(&((r#__sdf_p_37).0.r#revision));
    let r#__sdf_local_370 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_369) == ::core::convert::identity(r#__sdf_local_370))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Relation, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_371 = ::core::clone::Clone::clone(&((r#__sdf_p_37).0.r#element));
    let r#__sdf_local_372 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_371) == ::core::convert::identity(r#__sdf_local_372))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Relation, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
}
}
}
}
}
}
}
}
};
    return {
    let _ = ();
::core::result::Result::<r#Relation, ::std::string::String>::Ok({
    let r#__sdf_local_373 = ::core::clone::Clone::clone(&(r#__sdf_p_36));
    let r#__sdf_local_374 = ::core::clone::Clone::clone(&(r#__sdf_p_37));
    let _ = ();
r#Relation(__sdf_record_fields_109{r#role: ::core::convert::identity(r#__sdf_local_373), r#parent: ::core::convert::identity(r#__sdf_local_374)})
})
};
  }
pub fn r#make_entry(r#__sdf_p_38: r#ElementRef, r#__sdf_p_39: ::std::string::String, r#__sdf_p_40: ::std::vec::Vec<r#Location>, r#__sdf_p_41: ::std::vec::Vec<r#Relation>) -> ::core::result::Result<r#Entry, ::std::string::String> {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_375 = ::core::clone::Clone::clone(&((r#__sdf_p_38).0.r#artifact));
    let r#__sdf_local_376 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_375) == ::core::convert::identity(r#__sdf_local_376))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Entry, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_377 = ::core::clone::Clone::clone(&((r#__sdf_p_38).0.r#revision));
    let r#__sdf_local_378 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_377) == ::core::convert::identity(r#__sdf_local_378))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Entry, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_379 = ::core::clone::Clone::clone(&((r#__sdf_p_38).0.r#element));
    let r#__sdf_local_380 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_379) == ::core::convert::identity(r#__sdf_local_380))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Entry, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_381 = ::core::clone::Clone::clone(&(r#__sdf_p_39));
    let r#__sdf_local_382 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_381) == ::core::convert::identity(r#__sdf_local_382))
}) {
    return {
    let _ = ();
::core::result::Result::<r#Entry, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
}
}
}
}
}
}
}
}
};
    return {
    let _ = ();
::core::result::Result::<r#Entry, ::std::string::String>::Ok({
    let r#__sdf_local_383 = ::core::clone::Clone::clone(&(r#__sdf_p_38));
    let r#__sdf_local_384 = ::core::clone::Clone::clone(&(r#__sdf_p_39));
    let r#__sdf_local_385 = ::core::clone::Clone::clone(&(r#__sdf_p_40));
    let r#__sdf_local_386 = ::core::clone::Clone::clone(&(r#__sdf_p_41));
    let _ = ();
r#Entry(__sdf_record_fields_112{r#element: ::core::convert::identity(r#__sdf_local_383), r#kind: ::core::convert::identity(r#__sdf_local_384), r#locations: ::core::convert::identity(r#__sdf_local_385), r#relations: ::core::convert::identity(r#__sdf_local_386)})
})
};
  }
fn r#__sdf_fn_126(r#__sdf_p_42: &::std::vec::Vec<r#Entry>, r#__sdf_p_43: &r#ElementRef, r#__sdf_p_44: &::core::primitive::u64) -> ::core::option::Option<::core::primitive::u64> {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_387 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_44)))
};
    let r#__sdf_local_388 = {
    let _ = ();
__sdf_seq_len(&((*r#__sdf_p_42)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_387) > ::core::convert::identity(r#__sdf_local_388))
}) {
    return {
    let _ = ();
::core::option::Option::<::core::primitive::u64>::None
};
} else {
{
    let _ = ();
()
}
}
}
};
    {
    #[allow(unused_mut)] let mut r#__sdf_local_45 = {
    let _ = ();
0u64
};
    while {
    let r#__sdf_local_390 = ::core::clone::Clone::clone(&(r#__sdf_local_45));
    let r#__sdf_local_391 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_44)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_390) < ::core::convert::identity(r#__sdf_local_391))
} {
    let r#__sdf_local_46 = ::core::clone::Clone::clone(&(({
    let r#__sdf_local_392 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_42)))
};
    let r#__sdf_local_393 = ::core::clone::Clone::clone(&(r#__sdf_local_45));
    let _ = ();
__sdf_seq_read(::core::convert::identity(r#__sdf_local_392), ::core::convert::identity(r#__sdf_local_393))
}).0.r#element));
    let _ = {
    let _ = ();
{
if ({
r#__sdf_fn_122(&r#__sdf_local_46, &(*r#__sdf_p_43))
}) {
    return {
    let _ = ();
::core::option::Option::<::core::primitive::u64>::Some(::core::clone::Clone::clone(&(r#__sdf_local_45)))
};
} else {
{
    let _ = ();
()
}
}
}
};
    r#__sdf_local_45 = (r#__sdf_local_45).checked_add(1u64).expect("SDF counter step");
    }
    }
    return {
    let _ = ();
::core::option::Option::<::core::primitive::u64>::None
};
  }
fn r#__sdf_fn_127(r#__sdf_p_47: &::std::vec::Vec<::std::string::String>, r#__sdf_p_48: &::std::string::String) -> ::core::primitive::bool {
    for __sdf_each_49 in ({
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_47)))
}).iter().cloned() {
    let r#__sdf_local_49 = __sdf_each_49;
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_395 = ::core::clone::Clone::clone(&(r#__sdf_local_49));
    let r#__sdf_local_396 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_48)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_395) == ::core::convert::identity(r#__sdf_local_396))
}) {
    return {
    let _ = ();
true
};
} else {
{
    let _ = ();
()
}
}
}
};
    }
    return {
    let _ = ();
false
};
  }
pub fn r#validate(r#__sdf_p_50: ::std::vec::Vec<r#Entry>, r#__sdf_p_51: ::core::primitive::u64, r#__sdf_p_52: ::core::primitive::u64) -> ::core::result::Result<::core::primitive::bool, ::std::string::String> {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_398 = {
    let r#__sdf_local_397 = ::core::clone::Clone::clone(&(r#__sdf_p_50));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_397)))
};
    let r#__sdf_local_399 = ::core::clone::Clone::clone(&(r#__sdf_p_51));
    let _ = ();
(::core::convert::identity(r#__sdf_local_398) > ::core::convert::identity(r#__sdf_local_399))
}) {
    return {
    let _ = ();
::core::result::Result::<::core::primitive::bool, ::std::string::String>::Err({
    let _ = ();
String::from("entry-limit")
})
};
} else {
{
    let _ = ();
()
}
}
}
};
    #[allow(unused_mut)] let mut r#__sdf_local_53 = {
    let _ = ();
0u64
};
    {
    #[allow(unused_mut)] let mut r#__sdf_local_54 = {
    let _ = ();
0u64
};
    while {
    let r#__sdf_local_402 = ::core::clone::Clone::clone(&(r#__sdf_local_54));
    let r#__sdf_local_403 = {
    let r#__sdf_local_401 = ::core::clone::Clone::clone(&(r#__sdf_p_50));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_401)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_402) < ::core::convert::identity(r#__sdf_local_403))
} {
    let r#__sdf_local_55 = {
    let r#__sdf_local_404 = ::core::clone::Clone::clone(&(r#__sdf_p_50));
    let r#__sdf_local_405 = ::core::clone::Clone::clone(&(r#__sdf_local_54));
    let _ = ();
__sdf_seq_read(::core::convert::identity(r#__sdf_local_404), ::core::convert::identity(r#__sdf_local_405))
};
    let _ = {
    let _ = ();
{
if ({
r#__sdf_fn_121(&((r#__sdf_local_55).0.r#element))
}) {
    return {
    let _ = ();
::core::result::Result::<::core::primitive::bool, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
{
if ({
    let r#__sdf_local_406 = ::core::clone::Clone::clone(&((r#__sdf_local_55).0.r#kind));
    let r#__sdf_local_407 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_406) == ::core::convert::identity(r#__sdf_local_407))
}) {
    return {
    let _ = ();
::core::result::Result::<::core::primitive::bool, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-identity")
})
};
} else {
{
    let _ = ();
()
}
}
}
}
}
}
};
    let _ = {
    let _ = ();
{
if ((match &({
r#__sdf_fn_126(&r#__sdf_p_50, &((r#__sdf_local_55).0.r#element), &r#__sdf_local_54)
}) {
::core::option::Option::Some(_) => {
true
},
::core::option::Option::None => {
false
},
})) {
    return {
    let _ = ();
::core::result::Result::<::core::primitive::bool, ::std::string::String>::Err({
    let _ = ();
String::from("duplicate-element")
})
};
} else {
{
    let _ = ();
()
}
}
}
};
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_411 = {
    let r#__sdf_local_408 = ::core::clone::Clone::clone(&((r#__sdf_local_55).0.r#relations));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_408)))
};
    let r#__sdf_local_412 = {
    let r#__sdf_local_409 = ::core::clone::Clone::clone(&(r#__sdf_p_52));
    let r#__sdf_local_410 = ::core::clone::Clone::clone(&(r#__sdf_local_53));
    let _ = ();
(::core::convert::identity(r#__sdf_local_409)).checked_sub(::core::convert::identity(r#__sdf_local_410)).expect("checked subtraction")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_411) > ::core::convert::identity(r#__sdf_local_412))
}) {
    return {
    let _ = ();
::core::result::Result::<::core::primitive::bool, ::std::string::String>::Err({
    let _ = ();
String::from("link-limit")
})
};
} else {
{
    let _ = ();
()
}
}
}
};
    let _ = {
    let r#__sdf_local_416 = {
    let r#__sdf_local_414 = ::core::clone::Clone::clone(&(r#__sdf_local_53));
    let r#__sdf_local_415 = {
    let r#__sdf_local_413 = ::core::clone::Clone::clone(&((r#__sdf_local_55).0.r#relations));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_413)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_414)).checked_add(::core::convert::identity(r#__sdf_local_415)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_53 = ::core::convert::identity(r#__sdf_local_416);
::core::clone::Clone::clone(&(r#__sdf_local_53))
};
    for __sdf_each_56 in (::core::clone::Clone::clone(&((r#__sdf_local_55).0.r#relations))).iter().cloned() {
    let r#__sdf_local_56 = __sdf_each_56;
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_418 = ::core::clone::Clone::clone(&((r#__sdf_local_56).0.r#role));
    let r#__sdf_local_419 = {
    let _ = ();
String::from("")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_418) == ::core::convert::identity(r#__sdf_local_419))
}) {
    return {
    let _ = ();
::core::result::Result::<::core::primitive::bool, ::std::string::String>::Err({
    let _ = ();
String::from("invalid-role")
})
};
} else {
{
    let _ = ();
()
}
}
}
};
    let _ = {
    let _ = ();
{
if ((match &({
r#__sdf_fn_126(&r#__sdf_p_50, &((r#__sdf_local_56).0.r#parent), &r#__sdf_local_54)
}) {
::core::option::Option::Some(_) => {
true
},
::core::option::Option::None => {
false
},
})) {
{
    let _ = ();
()
}
} else {
    return {
    let _ = ();
::core::result::Result::<::core::primitive::bool, ::std::string::String>::Err({
    let _ = ();
String::from("parent-not-earlier")
})
};
}
}
};
    }
    r#__sdf_local_54 = (r#__sdf_local_54).checked_add(1u64).expect("SDF counter step");
    }
    }
    return {
    let _ = ();
::core::result::Result::<::core::primitive::bool, ::std::string::String>::Ok({
    let _ = ();
true
})
};
  }
fn r#__sdf_fn_129(r#__sdf_p_57: &::std::vec::Vec<r#ElementRef>, r#__sdf_p_58: &::std::vec::Vec<r#ElementRef>) -> ::std::vec::Vec<r#ElementRef> {
    return {
    let _ = ();
{ let (__sdf_count, mut __sdf_items) = __sdf_sequence_storage::<r#ElementRef>({
    let r#__sdf_local_420 = {
    let _ = ();
__sdf_seq_len(&((*r#__sdf_p_57)))
};
    let r#__sdf_local_421 = {
    let _ = ();
__sdf_seq_len(&((*r#__sdf_p_58)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_420)).checked_add(::core::convert::identity(r#__sdf_local_421)).expect("checked addition")
}); for r#__sdf_local_59 in 0..__sdf_count {
__sdf_items.push({
{
    let _ = ();
{
if ({
    let r#__sdf_local_422 = ::core::clone::Clone::clone(&(r#__sdf_local_59));
    let r#__sdf_local_423 = {
    let _ = ();
__sdf_seq_len(&((*r#__sdf_p_57)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_422) < ::core::convert::identity(r#__sdf_local_423))
}) {
{
    let r#__sdf_local_424 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_57)))
};
    let r#__sdf_local_425 = ::core::clone::Clone::clone(&(r#__sdf_local_59));
    let _ = ();
__sdf_seq_read(::core::convert::identity(r#__sdf_local_424), ::core::convert::identity(r#__sdf_local_425))
}
} else {
{
    let r#__sdf_local_428 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_58)))
};
    let r#__sdf_local_429 = {
    let r#__sdf_local_426 = ::core::clone::Clone::clone(&(r#__sdf_local_59));
    let r#__sdf_local_427 = {
    let _ = ();
__sdf_seq_len(&((*r#__sdf_p_57)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_426)).checked_sub(::core::convert::identity(r#__sdf_local_427)).expect("checked subtraction")
};
    let _ = ();
__sdf_seq_read(::core::convert::identity(r#__sdf_local_428), ::core::convert::identity(r#__sdf_local_429))
}
}
}
}
});
} __sdf_items }
};
  }
fn r#__sdf_fn_130(r#__sdf_p_60: &::std::vec::Vec<r#Location>, r#__sdf_p_61: &::std::vec::Vec<r#Location>) -> ::std::vec::Vec<r#Location> {
    return {
    let _ = ();
{ let (__sdf_count, mut __sdf_items) = __sdf_sequence_storage::<r#Location>({
    let r#__sdf_local_430 = {
    let _ = ();
__sdf_seq_len(&((*r#__sdf_p_60)))
};
    let r#__sdf_local_431 = {
    let _ = ();
__sdf_seq_len(&((*r#__sdf_p_61)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_430)).checked_add(::core::convert::identity(r#__sdf_local_431)).expect("checked addition")
}); for r#__sdf_local_62 in 0..__sdf_count {
__sdf_items.push({
{
    let _ = ();
{
if ({
    let r#__sdf_local_432 = ::core::clone::Clone::clone(&(r#__sdf_local_62));
    let r#__sdf_local_433 = {
    let _ = ();
__sdf_seq_len(&((*r#__sdf_p_60)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_432) < ::core::convert::identity(r#__sdf_local_433))
}) {
{
    let r#__sdf_local_434 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_60)))
};
    let r#__sdf_local_435 = ::core::clone::Clone::clone(&(r#__sdf_local_62));
    let _ = ();
__sdf_seq_read(::core::convert::identity(r#__sdf_local_434), ::core::convert::identity(r#__sdf_local_435))
}
} else {
{
    let r#__sdf_local_438 = {
    let _ = ();
::core::clone::Clone::clone(&((*r#__sdf_p_61)))
};
    let r#__sdf_local_439 = {
    let r#__sdf_local_436 = ::core::clone::Clone::clone(&(r#__sdf_local_62));
    let r#__sdf_local_437 = {
    let _ = ();
__sdf_seq_len(&((*r#__sdf_p_60)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_436)).checked_sub(::core::convert::identity(r#__sdf_local_437)).expect("checked subtraction")
};
    let _ = ();
__sdf_seq_read(::core::convert::identity(r#__sdf_local_438), ::core::convert::identity(r#__sdf_local_439))
}
}
}
}
});
} __sdf_items }
};
  }
pub fn r#trace_origins(r#__sdf_p_63: ::std::vec::Vec<r#Entry>, r#__sdf_p_64: r#ElementRef, r#__sdf_p_65: ::std::vec::Vec<::std::string::String>, r#__sdf_p_66: ::core::primitive::u64, r#__sdf_p_67: ::core::primitive::u64) -> ::core::result::Result<::std::vec::Vec<r#Location>, ::std::string::String> {
    let r#__sdf_local_68 = {
    let r#__sdf_local_440 = ::core::clone::Clone::clone(&(r#__sdf_p_63));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_440)))
};
    let r#__sdf_local_69 = {
    let _ = ();
18446744073709551615u64
};
    let _ = (match &(r#validate(::core::clone::Clone::clone(&(r#__sdf_p_63)), ::core::clone::Clone::clone(&(r#__sdf_local_68)), {
    let _ = ();
::core::convert::identity(r#__sdf_local_69)
})) {
::core::result::Result::Err(__sdf_payload) => {
    let r#__sdf_local_70 = ::core::clone::Clone::clone(__sdf_payload);
    return {
    let _ = ();
::core::result::Result::<::std::vec::Vec<r#Location>, ::std::string::String>::Err(::core::clone::Clone::clone(&(r#__sdf_local_70)))
};
},
::core::result::Result::Ok(_) => {
{
    let _ = ();
()
}
},
});
    #[allow(unused_mut)] let mut r#__sdf_local_71 = {
    let r#__sdf_local_441 = ::core::clone::Clone::clone(&(r#__sdf_p_64));
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_441)])
};
    #[allow(unused_mut)] let mut r#__sdf_local_72 = {
    let _ = ();
::std::vec::Vec::<r#Location>::new()
};
    #[allow(unused_mut)] let mut r#__sdf_local_73 = {
    let _ = ();
0u64
};
    while {
    let _ = ();
{
if ({
    let r#__sdf_local_444 = {
    let r#__sdf_local_443 = ::core::clone::Clone::clone(&(r#__sdf_local_71));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_443)))
};
    let r#__sdf_local_445 = ::core::primitive::u64::try_from({
    let _ = ();
0i32
}).expect("integer conversion out of range");
    let _ = ();
(::core::convert::identity(r#__sdf_local_444) > ::core::convert::identity(r#__sdf_local_445))
}) {
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_446 = ::core::clone::Clone::clone(&(r#__sdf_local_73));
    let r#__sdf_local_447 = ::core::clone::Clone::clone(&(r#__sdf_p_66));
    let _ = ();
(::core::convert::identity(r#__sdf_local_446) >= ::core::convert::identity(r#__sdf_local_447))
}) {
    return {
    let _ = ();
::core::result::Result::<::std::vec::Vec<r#Location>, ::std::string::String>::Err({
    let _ = ();
String::from("trace-limit")
})
};
} else {
{
    let _ = ();
()
}
}
}
};
    let _ = {
    let r#__sdf_local_450 = {
    let r#__sdf_local_448 = ::core::clone::Clone::clone(&(r#__sdf_local_73));
    let r#__sdf_local_449 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_448)).checked_add(::core::convert::identity(r#__sdf_local_449)).expect("checked addition")
};
    let _ = ();
    r#__sdf_local_73 = ::core::convert::identity(r#__sdf_local_450);
::core::clone::Clone::clone(&(r#__sdf_local_73))
};
    let r#__sdf_local_74 = {
    let r#__sdf_local_451 = ::core::clone::Clone::clone(&(r#__sdf_local_71));
    let r#__sdf_local_452 = {
    let _ = ();
0u64
};
    let _ = ();
__sdf_seq_read(::core::convert::identity(r#__sdf_local_451), ::core::convert::identity(r#__sdf_local_452))
};
    let r#__sdf_local_75 = {
r#__sdf_fn_126(&r#__sdf_p_63, &r#__sdf_local_74, &r#__sdf_local_68)
};
    let _ = (match &(::core::clone::Clone::clone(&(r#__sdf_local_75))) {
::core::option::Option::Some(__sdf_payload) => {
    let r#__sdf_local_76 = ::core::clone::Clone::clone(__sdf_payload);
    {
    }
    let r#__sdf_local_77 = {
    let r#__sdf_local_453 = ::core::clone::Clone::clone(&(r#__sdf_p_63));
    let r#__sdf_local_454 = ::core::clone::Clone::clone(&(r#__sdf_local_76));
    let _ = ();
__sdf_seq_read(::core::convert::identity(r#__sdf_local_453), ::core::convert::identity(r#__sdf_local_454))
};
    let _ = {
    let _ = ();
{
if ({
    let r#__sdf_local_459 = {
    let r#__sdf_local_455 = ::core::clone::Clone::clone(&((r#__sdf_local_77).0.r#locations));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_455)))
};
    let r#__sdf_local_460 = {
    let r#__sdf_local_457 = ::core::clone::Clone::clone(&(r#__sdf_p_67));
    let r#__sdf_local_458 = {
    let r#__sdf_local_456 = ::core::clone::Clone::clone(&(r#__sdf_local_72));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_456)))
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_457)).checked_sub(::core::convert::identity(r#__sdf_local_458)).expect("checked subtraction")
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_459) > ::core::convert::identity(r#__sdf_local_460))
}) {
    return {
    let _ = ();
::core::result::Result::<::std::vec::Vec<r#Location>, ::std::string::String>::Err({
    let _ = ();
String::from("origin-limit")
})
};
} else {
{
    let _ = ();
()
}
}
}
};
    let _ = {
    let r#__sdf_local_461 = {
r#__sdf_fn_130(&r#__sdf_local_72, &((r#__sdf_local_77).0.r#locations))
};
    let _ = ();
    r#__sdf_local_72 = ::core::convert::identity(r#__sdf_local_461);
::core::clone::Clone::clone(&(r#__sdf_local_72))
};
    #[allow(unused_mut)] let mut r#__sdf_local_78 = {
    let _ = ();
::std::vec::Vec::<r#ElementRef>::new()
};
    for __sdf_each_79 in (::core::clone::Clone::clone(&((r#__sdf_local_77).0.r#relations))).iter().cloned() {
    let r#__sdf_local_79 = __sdf_each_79;
    let _ = {
    let _ = ();
{
if ({
r#__sdf_fn_127(&r#__sdf_p_65, &((r#__sdf_local_79).0.r#role))
}) {
    let _ = {
    let r#__sdf_local_464 = {
    let __sdf_arg_278_1 = {
    let r#__sdf_local_463 = ::core::clone::Clone::clone(&((r#__sdf_local_79).0.r#parent));
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_463)])
};
r#__sdf_fn_129(&r#__sdf_local_78, &(__sdf_arg_278_1))
};
    let _ = ();
    r#__sdf_local_78 = ::core::convert::identity(r#__sdf_local_464);
::core::clone::Clone::clone(&(r#__sdf_local_78))
};
{
    let _ = ();
()
}
} else {
{
    let _ = ();
()
}
}
}
};
    }
    let r#__sdf_local_81 = {
    let _ = ();
{ let (__sdf_count, mut __sdf_items) = __sdf_sequence_storage::<r#ElementRef>({
    let r#__sdf_local_466 = {
    let r#__sdf_local_465 = ::core::clone::Clone::clone(&(r#__sdf_local_71));
    let _ = ();
__sdf_seq_len(&(::core::convert::identity(r#__sdf_local_465)))
};
    let r#__sdf_local_467 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_466)).checked_sub(::core::convert::identity(r#__sdf_local_467)).expect("checked subtraction")
}); for r#__sdf_local_80 in 0..__sdf_count {
__sdf_items.push({
{
    let r#__sdf_local_470 = ::core::clone::Clone::clone(&(r#__sdf_local_71));
    let r#__sdf_local_471 = {
    let r#__sdf_local_468 = ::core::clone::Clone::clone(&(r#__sdf_local_80));
    let r#__sdf_local_469 = {
    let _ = ();
1u64
};
    let _ = ();
(::core::convert::identity(r#__sdf_local_468)).checked_add(::core::convert::identity(r#__sdf_local_469)).expect("checked addition")
};
    let _ = ();
__sdf_seq_read(::core::convert::identity(r#__sdf_local_470), ::core::convert::identity(r#__sdf_local_471))
}
});
} __sdf_items }
};
    let _ = {
    let r#__sdf_local_472 = {
r#__sdf_fn_129(&r#__sdf_local_78, &r#__sdf_local_81)
};
    let _ = ();
    r#__sdf_local_71 = ::core::convert::identity(r#__sdf_local_472);
::core::clone::Clone::clone(&(r#__sdf_local_71))
};
{
    let _ = ();
()
}
},
::core::option::Option::None => {
    {
    return {
    let _ = ();
::core::result::Result::<::std::vec::Vec<r#Location>, ::std::string::String>::Err({
    let _ = ();
String::from("unknown-element")
})
};
    }
},
});
{
    let _ = ();
true
}
} else {
{
    let _ = ();
false
}
}
}
} {
    }
    return {
    let _ = ();
::core::result::Result::<::std::vec::Vec<r#Location>, ::std::string::String>::Ok(::core::clone::Clone::clone(&(r#__sdf_local_72)))
};
  }
pub fn r#trace_authored(r#__sdf_p_82: ::std::vec::Vec<r#Entry>, r#__sdf_p_83: r#ElementRef, r#__sdf_p_84: ::core::primitive::u64, r#__sdf_p_85: ::core::primitive::u64) -> ::core::result::Result<::std::vec::Vec<r#Location>, ::std::string::String> {
    let r#__sdf_local_86 = {
    let r#__sdf_local_473 = {
    let _ = ();
String::from("emitted_from")
};
    let r#__sdf_local_474 = {
    let _ = ();
String::from("derived_from")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_473), ::core::convert::identity(r#__sdf_local_474)])
};
    return r#trace_origins({
    let _ = ();
::core::convert::identity(r#__sdf_p_82)
}, {
    let _ = ();
::core::convert::identity(r#__sdf_p_83)
}, {
    let _ = ();
::core::convert::identity(r#__sdf_local_86)
}, {
    let _ = ();
::core::convert::identity(r#__sdf_p_84)
}, {
    let _ = ();
::core::convert::identity(r#__sdf_p_85)
});
  }
pub fn r#trace_construction(r#__sdf_p_87: ::std::vec::Vec<r#Entry>, r#__sdf_p_88: r#ElementRef, r#__sdf_p_89: ::core::primitive::u64, r#__sdf_p_90: ::core::primitive::u64) -> ::core::result::Result<::std::vec::Vec<r#Location>, ::std::string::String> {
    let r#__sdf_local_91 = {
    let r#__sdf_local_475 = {
    let _ = ();
String::from("emitted_from")
};
    let r#__sdf_local_476 = {
    let _ = ();
String::from("constructed_at")
};
    let r#__sdf_local_477 = {
    let _ = ();
String::from("transformed_by")
};
    let _ = ();
::std::vec::Vec::from([::core::convert::identity(r#__sdf_local_475), ::core::convert::identity(r#__sdf_local_476), ::core::convert::identity(r#__sdf_local_477)])
};
    return r#trace_origins({
    let _ = ();
::core::convert::identity(r#__sdf_p_87)
}, {
    let _ = ();
::core::convert::identity(r#__sdf_p_88)
}, {
    let _ = ();
::core::convert::identity(r#__sdf_local_91)
}, {
    let _ = ();
::core::convert::identity(r#__sdf_p_89)
}, {
    let _ = ();
::core::convert::identity(r#__sdf_p_90)
});
  }
pub use ::chirp_retained_bytes::RetainedBytes as SdfBytes;
#[allow(dead_code)]
fn __sdf_admit_retained(value: SdfBytes) -> __SdfBytes { value }
#[allow(dead_code)]
fn __sdf_publish_retained(value: __SdfBytes) -> SdfBytes { value }
pub mod __sdf_public {
#[allow(unused_imports)]
use super::{__sdf_bytes_from_vec, __sdf_bytes_into_vec, __sdf_f32, __sdf_f64, __sdf_seq_from_vec, __sdf_seq_into_vec, __SdfBytes, __SdfOwner, __SdfOutput, __SdfSequence};
#[allow(unused_imports)]
use super::{__sdf_admit_retained, __sdf_publish_retained};
#[doc(hidden)]
pub fn __sdf_record_init_92_93(mut value: __sdf_loan_record_92, replacement: ::core::primitive::u64) -> __sdf_loan_record_92 { value.0.r#offset = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_92_94(mut value: __sdf_loan_record_92, replacement: ::core::primitive::u64) -> __sdf_loan_record_92 { value.0.r#line = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_92_95(mut value: __sdf_loan_record_92, replacement: ::core::primitive::u64) -> __sdf_loan_record_92 { value.0.r#column = replacement; value }
#[doc(hidden)]
pub use super::r#Position as r#__sdf_loan_record_92;
#[doc(hidden)]
pub fn __sdf_record_init_96_97(mut value: __sdf_loan_record_96, replacement: crate::__sdf_model::r#Position) -> __sdf_loan_record_96 { value.0.r#start = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_borrow_96_97(record_value: &__sdf_loan_record_96) -> &crate::__sdf_model::r#Position { &record_value.0.r#start }
#[doc(hidden)]
pub fn __sdf_record_init_96_98(mut value: __sdf_loan_record_96, replacement: crate::__sdf_model::r#Position) -> __sdf_loan_record_96 { value.0.r#end = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_borrow_96_98(record_value: &__sdf_loan_record_96) -> &crate::__sdf_model::r#Position { &record_value.0.r#end }
#[doc(hidden)]
pub use super::r#TextRange as r#__sdf_loan_record_96;
#[doc(hidden)]
pub fn __sdf_record_init_99_100(mut value: __sdf_loan_record_99, replacement: ::std::string::String) -> __sdf_loan_record_99 { value.0.r#source = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_99_101(mut value: __sdf_loan_record_99, replacement: ::core::primitive::u64) -> __sdf_loan_record_99 { value.0.r#start = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_99_102(mut value: __sdf_loan_record_99, replacement: ::core::primitive::u64) -> __sdf_loan_record_99 { value.0.r#end = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_99_103(mut value: __sdf_loan_record_99, replacement: ::core::option::Option<crate::__sdf_model::r#TextRange>) -> __sdf_loan_record_99 { value.0.r#text = replacement; value }
#[doc(hidden)]
pub use super::r#Location as r#__sdf_loan_record_99;
#[doc(hidden)]
pub fn __sdf_record_init_105_106(mut value: __sdf_loan_record_105, replacement: ::std::string::String) -> __sdf_loan_record_105 { value.0.r#artifact = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_105_107(mut value: __sdf_loan_record_105, replacement: ::std::string::String) -> __sdf_loan_record_105 { value.0.r#revision = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_105_108(mut value: __sdf_loan_record_105, replacement: ::std::string::String) -> __sdf_loan_record_105 { value.0.r#element = replacement; value }
#[doc(hidden)]
pub use super::r#ElementRef as r#__sdf_loan_record_105;
#[doc(hidden)]
pub fn __sdf_record_init_109_110(mut value: __sdf_loan_record_109, replacement: ::std::string::String) -> __sdf_loan_record_109 { value.0.r#role = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_109_111(mut value: __sdf_loan_record_109, replacement: crate::__sdf_model::r#ElementRef) -> __sdf_loan_record_109 { value.0.r#parent = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_borrow_109_111(record_value: &__sdf_loan_record_109) -> &crate::__sdf_model::r#ElementRef { &record_value.0.r#parent }
#[doc(hidden)]
pub use super::r#Relation as r#__sdf_loan_record_109;
#[doc(hidden)]
pub fn __sdf_record_init_112_113(mut value: __sdf_loan_record_112, replacement: crate::__sdf_model::r#ElementRef) -> __sdf_loan_record_112 { value.0.r#element = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_borrow_112_113(record_value: &__sdf_loan_record_112) -> &crate::__sdf_model::r#ElementRef { &record_value.0.r#element }
#[doc(hidden)]
pub fn __sdf_record_init_112_114(mut value: __sdf_loan_record_112, replacement: ::std::string::String) -> __sdf_loan_record_112 { value.0.r#kind = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_112_115(mut value: __sdf_loan_record_112, replacement: ::std::vec::Vec<crate::__sdf_model::r#Location>) -> __sdf_loan_record_112 { value.0.r#locations = replacement; value }
#[doc(hidden)]
pub fn __sdf_record_init_112_116(mut value: __sdf_loan_record_112, replacement: ::std::vec::Vec<crate::__sdf_model::r#Relation>) -> __sdf_loan_record_112 { value.0.r#relations = replacement; value }
#[doc(hidden)]
pub use super::r#Entry as r#__sdf_loan_record_112;
#[doc(hidden)]
pub use super::r#binary_location as r#__sdf_native_record_call_117;
#[doc(hidden)]
pub use super::r#text_position as r#__sdf_native_record_call_118;
#[doc(hidden)]
pub use super::r#text_location as r#__sdf_native_record_call_119;
#[doc(hidden)]
pub use super::r#detach_location as r#__sdf_native_record_call_120;
#[doc(hidden)]
pub use super::r#make_element_ref as r#__sdf_native_record_call_123;
#[doc(hidden)]
pub use super::r#make_relation as r#__sdf_native_record_call_124;
#[doc(hidden)]
pub use super::r#make_entry as r#__sdf_native_record_call_125;
#[doc(hidden)]
pub use super::r#validate as r#__sdf_native_record_call_128;
#[doc(hidden)]
pub use super::r#trace_origins as r#__sdf_native_record_call_131;
#[doc(hidden)]
pub use super::r#trace_authored as r#__sdf_native_record_call_132;
#[doc(hidden)]
pub use super::r#trace_construction as r#__sdf_native_record_call_133;
mod __sdf_byte_native {
    use super::super::{__sdf_bytes_range, __SdfOwner};

    pub struct ByteStorageOwner { pub(super) raw: __SdfOwner<Vec<u8>> }
    impl ByteStorageOwner {
        pub fn from_vec(bytes: Vec<u8>) -> Self { Self::with_release(bytes, drop) }
        pub fn with_release(bytes: Vec<u8>, release: fn(Vec<u8>)) -> Self {
            Self { raw: __SdfOwner::new(bytes, release) }
        }
        pub fn into_vec(self) -> Vec<u8> { self.raw.take() }
        pub fn read(&self) -> ByteInput<'_> { ByteInput::from_slice(self.raw.as_slice()) }
        pub fn write(&mut self) -> ByteLoan<'_> { ByteLoan { raw: self.raw.as_mut_slice() } }
    }

    #[derive(Clone)]
    pub struct ByteInput<'a> { pub(super) raw: &'a [u8] }
    impl<'a> ByteInput<'a> {
        pub fn from_slice(raw: &'a [u8]) -> Self { Self { raw } }
        pub fn len(&self) -> u64 { self.raw.len() as u64 }
        pub fn is_empty(&self) -> bool { self.raw.is_empty() }
        pub fn slice(&self, offset: u64, length: u64) -> Self {
            Self { raw: &self.raw[__sdf_bytes_range(self.raw.len(), offset, length)] }
        }
        pub fn with_slice<R>(&self, read: impl FnOnce(&[u8]) -> R) -> R { read(self.raw) }
    }

    pub struct ByteLoan<'a> { pub(super) raw: &'a mut [u8] }
    impl ByteLoan<'_> {
        pub fn len(&self) -> u64 { self.raw.len() as u64 }
        pub fn is_empty(&self) -> bool { self.raw.is_empty() }
        pub fn read(&self) -> ByteInput<'_> { ByteInput::from_slice(self.raw) }
        pub fn reborrow(&mut self) -> ByteLoan<'_> { ByteLoan { raw: self.raw } }
        pub fn slice(&mut self, offset: u64, length: u64) -> ByteLoan<'_> {
            let range = __sdf_bytes_range(self.raw.len(), offset, length);
            ByteLoan { raw: &mut self.raw[range] }
        }
        pub fn split_at(self, offset: u64) -> (Self, Self) {
            let at = __sdf_bytes_range(self.raw.len(), offset, 0).start;
            let (left, right) = self.raw.split_at_mut(at);
            (Self { raw: left }, Self { raw: right })
        }
        pub fn with_mut_slice<R>(&mut self, write: impl FnOnce(&mut [u8]) -> R) -> R { write(self.raw) }
    }

    pub trait ByteValue {
        type Raw;
        fn encode(self) -> Self::Raw;
        fn decode(raw: Self::Raw) -> Self;
    }
    impl ByteValue for ByteStorageOwner {
        type Raw = __SdfOwner<Vec<u8>>;
        fn encode(self) -> Self::Raw { self.raw }
        fn decode(raw: Self::Raw) -> Self { Self { raw } }
    }
    macro_rules! unchanged {
        ($($ty:ty),* $(,)?) => { $(impl ByteValue for $ty {
            type Raw = Self;
            fn encode(self) -> Self { self }
            fn decode(raw: Self) -> Self { raw }
        })* };
    }
    unchanged!((), bool, char, String, u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, f32, f64);
    impl<T: ByteValue> ByteValue for Option<T> {
        type Raw = Option<T::Raw>;
        fn encode(self) -> Self::Raw { self.map(T::encode) }
        fn decode(raw: Self::Raw) -> Self { raw.map(T::decode) }
    }
    impl<T: ByteValue> ByteValue for Vec<T> {
        type Raw = Vec<T::Raw>;
        fn encode(self) -> Self::Raw { self.into_iter().map(T::encode).collect() }
        fn decode(raw: Self::Raw) -> Self { raw.into_iter().map(T::decode).collect() }
    }
    impl<T: ByteValue, E: ByteValue> ByteValue for Result<T, E> {
        type Raw = Result<T::Raw, E::Raw>;
        fn encode(self) -> Self::Raw { self.map(T::encode).map_err(E::encode) }
        fn decode(raw: Self::Raw) -> Self { raw.map(T::decode).map_err(E::decode) }
    }

    pub struct ByteSlot<T: ByteValue> { raw: Option<T::Raw> }
    pub struct ByteSlotInput<'a, T: ByteValue> { pub(super) raw: &'a T::Raw }
    pub struct ByteSlotLoan<'a, T: ByteValue> {
        #[allow(dead_code)]
        pub(super) raw: &'a mut T::Raw,
    }
    pub struct ByteSlotOutput<'a, T: ByteValue> {
        #[allow(dead_code)]
        pub(super) raw: &'a mut Option<T::Raw>,
    }
    impl<T: ByteValue> ByteSlot<T> {
        pub fn empty() -> Self { Self { raw: None } }
        pub fn new(value: T) -> Self { Self { raw: Some(value.encode()) } }
        pub fn take(mut self) -> Option<T> { self.raw.take().map(T::decode) }
        pub fn is_initialized(&self) -> bool { self.raw.is_some() }
        pub fn input(&self) -> ByteSlotInput<'_, T> {
            ByteSlotInput { raw: self.raw.as_ref().expect("byte slot not initialized") }
        }
        pub fn loan(&mut self) -> ByteSlotLoan<'_, T> {
            ByteSlotLoan { raw: self.raw.as_mut().expect("byte slot not initialized") }
        }
        pub fn output(&mut self) -> ByteSlotOutput<'_, T> { ByteSlotOutput { raw: &mut self.raw } }
    }
    impl ByteSlotInput<'_, ByteStorageOwner> {
        pub fn bytes(&self) -> ByteInput<'_> { ByteInput::from_slice(self.raw.as_slice()) }
    }
}
pub use __sdf_byte_native::{ByteInput, ByteLoan, ByteStorageOwner, ByteSlot, ByteSlotInput, ByteSlotLoan, ByteSlotOutput};pub use super::SdfBytes as RetainedBytes;
pub use super::r#Position;
#[allow(non_snake_case)]
impl r#Position {
pub fn r#get_offset(&self) -> &::core::primitive::u64 { &self.0.r#offset }
pub fn r#get_line(&self) -> &::core::primitive::u64 { &self.0.r#line }
pub fn r#get_column(&self) -> &::core::primitive::u64 { &self.0.r#column }
}
impl ::core::cmp::PartialEq for r#Position { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#offset == other.0.r#offset && self.0.r#line == other.0.r#line && self.0.r#column == other.0.r#column } }
impl ::core::cmp::Eq for r#Position {}
impl ::core::fmt::Debug for r#Position { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("Position").field("offset", &self.0.r#offset).field("line", &self.0.r#line).field("column", &self.0.r#column).finish() } }
pub(super) fn __sdf_into_92(value: r#Position) -> super::r#Position { value }
pub(super) fn __sdf_from_92(value: super::r#Position) -> r#Position { value }
pub use super::r#TextRange;
#[allow(non_snake_case)]
impl r#TextRange {
pub fn r#get_start(&self) -> &r#Position { &self.0.r#start }
pub fn r#get_end(&self) -> &r#Position { &self.0.r#end }
}
impl ::core::cmp::PartialEq for r#TextRange { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#start == other.0.r#start && self.0.r#end == other.0.r#end } }
impl ::core::cmp::Eq for r#TextRange {}
impl ::core::fmt::Debug for r#TextRange { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("TextRange").field("start", &self.0.r#start).field("end", &self.0.r#end).finish() } }
pub(super) fn __sdf_into_96(value: r#TextRange) -> super::r#TextRange { value }
pub(super) fn __sdf_from_96(value: super::r#TextRange) -> r#TextRange { value }
pub use super::r#Location;
#[allow(non_snake_case)]
impl r#Location {
pub fn r#get_source(&self) -> &::std::string::String { &self.0.r#source }
pub fn r#get_start(&self) -> &::core::primitive::u64 { &self.0.r#start }
pub fn r#get_end(&self) -> &::core::primitive::u64 { &self.0.r#end }
pub fn r#get_text(&self) -> &::core::option::Option<r#TextRange> { &self.0.r#text }
pub fn r#get_bytes(&self) -> &RetainedBytes { &self.0.r#bytes }
}
impl ::core::cmp::PartialEq for r#Location { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#source == other.0.r#source && self.0.r#start == other.0.r#start && self.0.r#end == other.0.r#end && self.0.r#text == other.0.r#text && self.0.r#bytes == other.0.r#bytes } }
impl ::core::cmp::Eq for r#Location {}
impl ::core::fmt::Debug for r#Location { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("Location").field("source", &self.0.r#source).field("start", &self.0.r#start).field("end", &self.0.r#end).field("text", &self.0.r#text).field("bytes", &self.0.r#bytes).finish() } }
pub(super) fn __sdf_into_99(value: r#Location) -> super::r#Location { value }
pub(super) fn __sdf_from_99(value: super::r#Location) -> r#Location { value }
pub use super::r#ElementRef;
#[allow(non_snake_case)]
impl r#ElementRef {
pub fn r#get_artifact(&self) -> &::std::string::String { &self.0.r#artifact }
pub fn r#get_revision(&self) -> &::std::string::String { &self.0.r#revision }
pub fn r#get_element(&self) -> &::std::string::String { &self.0.r#element }
}
impl ::core::cmp::PartialEq for r#ElementRef { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#artifact == other.0.r#artifact && self.0.r#revision == other.0.r#revision && self.0.r#element == other.0.r#element } }
impl ::core::cmp::Eq for r#ElementRef {}
impl ::core::fmt::Debug for r#ElementRef { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("ElementRef").field("artifact", &self.0.r#artifact).field("revision", &self.0.r#revision).field("element", &self.0.r#element).finish() } }
pub(super) fn __sdf_into_105(value: r#ElementRef) -> super::r#ElementRef { value }
pub(super) fn __sdf_from_105(value: super::r#ElementRef) -> r#ElementRef { value }
pub use super::r#Relation;
#[allow(non_snake_case)]
impl r#Relation {
pub fn r#get_role(&self) -> &::std::string::String { &self.0.r#role }
pub fn r#get_parent(&self) -> &r#ElementRef { &self.0.r#parent }
}
impl ::core::cmp::PartialEq for r#Relation { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#role == other.0.r#role && self.0.r#parent == other.0.r#parent } }
impl ::core::cmp::Eq for r#Relation {}
impl ::core::fmt::Debug for r#Relation { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("Relation").field("role", &self.0.r#role).field("parent", &self.0.r#parent).finish() } }
pub(super) fn __sdf_into_109(value: r#Relation) -> super::r#Relation { value }
pub(super) fn __sdf_from_109(value: super::r#Relation) -> r#Relation { value }
pub use super::r#Entry;
#[allow(non_snake_case)]
impl r#Entry {
pub fn r#get_element(&self) -> &r#ElementRef { &self.0.r#element }
pub fn r#get_kind(&self) -> &::std::string::String { &self.0.r#kind }
pub fn r#get_locations(&self) -> &::std::vec::Vec<r#Location> { &self.0.r#locations }
pub fn r#get_relations(&self) -> &::std::vec::Vec<r#Relation> { &self.0.r#relations }
}
impl ::core::cmp::PartialEq for r#Entry { fn eq(&self, other: &Self) -> bool { let _ = other; true && self.0.r#element == other.0.r#element && self.0.r#kind == other.0.r#kind && self.0.r#locations == other.0.r#locations && self.0.r#relations == other.0.r#relations } }
impl ::core::cmp::Eq for r#Entry {}
impl ::core::fmt::Debug for r#Entry { fn fmt(&self, state: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { state.debug_struct("Entry").field("element", &self.0.r#element).field("kind", &self.0.r#kind).field("locations", &self.0.r#locations).field("relations", &self.0.r#relations).finish() } }
pub(super) fn __sdf_into_112(value: r#Entry) -> super::r#Entry { value }
pub(super) fn __sdf_from_112(value: super::r#Entry) -> r#Entry { value }
pub fn r#binary_location(arg_0: ::std::string::String, arg_1: RetainedBytes, arg_2: ::core::primitive::u64, arg_3: ::core::primitive::u64) -> ::core::result::Result<r#Location, ::std::string::String> { (super::r#binary_location(arg_0, __sdf_admit_retained(arg_1), arg_2, arg_3)).map(|__sdf_item| __sdf_from_99(__sdf_item)).map_err(|__sdf_item| __sdf_item) }
pub fn r#text_position(arg_4: RetainedBytes, arg_5: ::core::primitive::u64) -> ::core::result::Result<r#Position, ::std::string::String> { (super::r#text_position(__sdf_admit_retained(arg_4), arg_5)).map(|__sdf_item| __sdf_from_92(__sdf_item)).map_err(|__sdf_item| __sdf_item) }
pub fn r#text_location(arg_16: ::std::string::String, arg_17: RetainedBytes, arg_18: ::core::primitive::u64, arg_19: ::core::primitive::u64) -> ::core::result::Result<r#Location, ::std::string::String> { (super::r#text_location(arg_16, __sdf_admit_retained(arg_17), arg_18, arg_19)).map(|__sdf_item| __sdf_from_99(__sdf_item)).map_err(|__sdf_item| __sdf_item) }
pub fn r#detach_location(arg_29: r#Location) -> r#Location { __sdf_from_99(super::r#detach_location(__sdf_into_99(arg_29))) }
pub fn r#make_element_ref(arg_33: ::std::string::String, arg_34: ::std::string::String, arg_35: ::std::string::String) -> ::core::result::Result<r#ElementRef, ::std::string::String> { (super::r#make_element_ref(arg_33, arg_34, arg_35)).map(|__sdf_item| __sdf_from_105(__sdf_item)).map_err(|__sdf_item| __sdf_item) }
pub fn r#make_relation(arg_36: ::std::string::String, arg_37: r#ElementRef) -> ::core::result::Result<r#Relation, ::std::string::String> { (super::r#make_relation(arg_36, __sdf_into_105(arg_37))).map(|__sdf_item| __sdf_from_109(__sdf_item)).map_err(|__sdf_item| __sdf_item) }
pub fn r#make_entry(arg_38: r#ElementRef, arg_39: ::std::string::String, arg_40: ::std::vec::Vec<r#Location>, arg_41: ::std::vec::Vec<r#Relation>) -> ::core::result::Result<r#Entry, ::std::string::String> { (super::r#make_entry(__sdf_into_105(arg_38), arg_39, arg_40, arg_41)).map(|__sdf_item| __sdf_from_112(__sdf_item)).map_err(|__sdf_item| __sdf_item) }
pub fn r#validate(arg_50: ::std::vec::Vec<r#Entry>, arg_51: ::core::primitive::u64, arg_52: ::core::primitive::u64) -> ::core::result::Result<::core::primitive::bool, ::std::string::String> { (super::r#validate(arg_50, arg_51, arg_52)).map(|__sdf_item| __sdf_item).map_err(|__sdf_item| __sdf_item) }
pub fn r#trace_origins(arg_63: ::std::vec::Vec<r#Entry>, arg_64: r#ElementRef, arg_65: ::std::vec::Vec<::std::string::String>, arg_66: ::core::primitive::u64, arg_67: ::core::primitive::u64) -> ::core::result::Result<::std::vec::Vec<r#Location>, ::std::string::String> { (super::r#trace_origins(arg_63, __sdf_into_105(arg_64), arg_65, arg_66, arg_67)).map(|__sdf_item| __sdf_item).map_err(|__sdf_item| __sdf_item) }
pub fn r#trace_authored(arg_82: ::std::vec::Vec<r#Entry>, arg_83: r#ElementRef, arg_84: ::core::primitive::u64, arg_85: ::core::primitive::u64) -> ::core::result::Result<::std::vec::Vec<r#Location>, ::std::string::String> { (super::r#trace_authored(arg_82, __sdf_into_105(arg_83), arg_84, arg_85)).map(|__sdf_item| __sdf_item).map_err(|__sdf_item| __sdf_item) }
pub fn r#trace_construction(arg_87: ::std::vec::Vec<r#Entry>, arg_88: r#ElementRef, arg_89: ::core::primitive::u64, arg_90: ::core::primitive::u64) -> ::core::result::Result<::std::vec::Vec<r#Location>, ::std::string::String> { (super::r#trace_construction(arg_87, __sdf_into_105(arg_88), arg_89, arg_90)).map(|__sdf_item| __sdf_item).map_err(|__sdf_item| __sdf_item) }
}
}
pub use __sdf_model::__sdf_public::*;
