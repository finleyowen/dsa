//! Numeric module
//!
//! Defines the `Num` trait that groups together built-in traits that numeric
//! types should implement.

use std::ops::Add;

/// Groups together built-in traits that numeric types should implement.
///
/// The `Num` trait is implemented on all the built-in integer and floating
/// point types.
pub trait Num: Sized + PartialOrd + PartialEq + Clone + Add<Output = Self> {
    fn zero() -> Self;
}

/// Returns the sum of two edges only if they both not exist, otherwise
/// returns `None`.
///
/// In other words, `None` behaves like infinity in this function.
pub fn add_if<E: Num>(a: &Option<E>, b: &Option<E>) -> Option<E> {
    if let Some(a_val) = a {
        if let Some(b_val) = b {
            // a and b both exist
            return Some(a_val.clone() + b_val.clone());
        }
    }
    None
}

/// Returns the minimum of two edges if they both exist, the edge that exists
/// if only one edge exists, otherwise `None`.
///
/// In other words, `None` behaves like infinity in this function.
pub fn min_if<E: Num>(a: &Option<E>, b: &Option<E>) -> Option<E> {
    if let Some(a_val) = &a {
        if let Some(b_val) = &b {
            if a_val < b_val {
                // a < b
                return a.clone();
            } else {
                // b < a
                return b.clone();
            }
        }
        // a exists, b doesn't
        return a.clone();
    }
    // a doesn't exist, b may or may not
    return b.clone();
}

/// Returns a boolean indicating if `a > b`, where `None` behaves like infinity.
/// In other words, `gt(&Some(i), None)` will always return false regardless of
/// the value of `i`.
pub fn gt<E: Num>(a: &Option<E>, b: &Option<E>) -> bool {
    if let Some(a_val) = a {
        if let Some(b_val) = b {
            // both a and b are finite
            return a_val > b_val;
        }
        // a is finite, b is infinite
        return false;
    }
    if let Some(_) = b {
        // a is infinite, b is finite
        return true;
    }
    // a is infinite, b is infinite
    return false;
}

// signed int types

impl Num for i8 {
    fn zero() -> Self {
        0
    }
}
impl Num for i16 {
    fn zero() -> Self {
        0
    }
}
impl Num for i32 {
    fn zero() -> Self {
        0
    }
}
impl Num for i64 {
    fn zero() -> Self {
        0
    }
}
impl Num for i128 {
    fn zero() -> Self {
        0
    }
}

// unsigned int types

impl Num for u8 {
    fn zero() -> Self {
        0
    }
}
impl Num for u16 {
    fn zero() -> Self {
        0
    }
}
impl Num for u32 {
    fn zero() -> Self {
        0
    }
}
impl Num for u64 {
    fn zero() -> Self {
        0
    }
}
impl Num for u128 {
    fn zero() -> Self {
        0
    }
}

impl Num for usize {
    fn zero() -> Self {
        0
    }
}

// floating point types

impl Num for f32 {
    fn zero() -> Self {
        0.0
    }
}
impl Num for f64 {
    fn zero() -> Self {
        0.0
    }
}
