#![deny(clippy::multiple_bound_locations)]
#![allow(dead_code)]

use pin_init::*;

#[pin_data]
struct LifetimeBound<'a, 'b: 'a> {
    #[borrowed]
    x: &'a (),
    y: &'b (),
}

#[pin_data]
struct LifetimeBoundCaptured<'a, 'b: 'a> {
    #[borrowed]
    x: &'b (),
    y: &'a (),
}

#[pin_data]
struct TypeBound<T: Copy> {
    #[borrowed]
    x: (),
    y: T,
}

#[pin_data]
struct TypeBoundCaptured<T: Copy> {
    #[borrowed]
    x: T,
}

#[pin_data]
struct ExistentialBound<'a>
where
    exists<'x>: 'a,
{
    #[borrowed]
    z: &'x (),
    y: &'a (),
}

#[pin_data]
struct TupleLifetimeBound<'a, 'b: 'a>(#[borrowed] &'b (), &'a ());
