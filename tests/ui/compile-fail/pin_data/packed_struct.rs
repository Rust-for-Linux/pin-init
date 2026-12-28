use core::marker::PhantomPinned;
use pin_init::*;

// All fields have an alignment of 1, so the compiler doesn't emit E0793.
#[pin_data]
#[repr(C, packed)]
struct Foo {
    a: u8,
    #[pin]
    pin: PhantomPinned,
}

#[repr(packed(1))]
#[pin_data]
struct Bar(u8, #[pin] PhantomPinned);

// Only one error is reported if the struct has field `cfg`s.
#[pin_data]
#[repr(packed)]
struct Baz {
    #[cfg(all())]
    a: u8,
    #[cfg(any())]
    b: u8,
}

// Unaligned fields do not cause additional errors.
#[pin_data]
#[cfg_attr(all(), repr(C, packed))]
struct Unaligned {
    a: u8,
    b: u32,
}

fn main() {}
