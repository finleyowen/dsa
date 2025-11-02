//! Numeric module
//!
//! Defines the `Num` trait that groups together built-in traits that numeric
//! types should implement.

use std::ops::Add;

/// Groups together built-in traits that numeric types should implement.
///
/// The `Num` trait is implemented on all the built-in integer and floating
/// point types.
pub trait Num: Sized + PartialOrd + PartialEq + Clone + Add<Output = Self> {}

// implemenet for integer types

impl Num for i8 {}
impl Num for i16 {}
impl Num for i32 {}
impl Num for i64 {}
impl Num for i128 {}

impl Num for u8 {}
impl Num for u16 {}
impl Num for u32 {}
impl Num for u64 {}
impl Num for u128 {}

impl Num for usize {}

// implemenet for floating point types

impl Num for f32 {}
impl Num for f64 {}
