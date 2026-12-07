#![allow(dead_code)]
use core::{marker::PhantomPinned, pin::Pin};
use pin_init::*;
trait Bar<'a, const ID: usize = 0> {
    fn bar(&mut self);
}
struct Foo<'a, 'b: 'a, T: Bar<'b> + ?Sized + 'a, const SIZE: usize = 0>
where
    T: Bar<'a, 1>,
{
    array: [u8; 1024 * 1024],
    r: &'b mut [&'a mut T; SIZE],
    _pin: PhantomPinned,
}
const _: () = {
    /// Pin-projections of [`Foo`]
    #[allow(dead_code, non_snake_case)]
    #[doc(hidden)]
    struct __Projection<
        '__this,
        'a,
        'b: 'a,
        T: Bar<'b> + ?Sized + 'a,
        const SIZE: usize = 0,
    >
    where
        T: Bar<'a, 1>,
    {
        array: &'__this mut [u8; 1024 * 1024],
        r: &'__this mut &'b mut [&'a mut T; SIZE],
        _pin: ::core::pin::Pin<&'__this mut PhantomPinned>,
        __this: ::core::marker::PhantomData<&'__this mut Foo<'a, 'b, T, SIZE>>,
    }
    /// Pin-projections of [`Foo`]
    #[allow(dead_code, non_snake_case, explicit_outlives_requirements)]
    #[doc(hidden)]
    struct __ProjectionLt<'__this, 'a, 'b, T, const SIZE: usize = 0>
    where
        'b: 'a,
        T: Bar<'b> + ?Sized + 'a,
        T: Bar<'a, 1>,
    {
        array: &'__this mut [u8; 1024 * 1024],
        r: &'__this mut &'b mut [&'a mut T; SIZE],
        _pin: ::core::pin::Pin<&'__this mut PhantomPinned>,
        ___pin_phantom_data: ::core::marker::PhantomData<
            &'__this mut Foo<'a, 'b, T, SIZE>,
        >,
    }
    #[allow(dead_code, non_snake_case, explicit_outlives_requirements)]
    #[doc(hidden)]
    struct __ProjectionRef<'__this, 'a, 'b, T, const SIZE: usize = 0>
    where
        'b: 'a,
        T: Bar<'b> + ?Sized + 'a,
        T: Bar<'a, 1>,
    {
        array: &'__this [u8; 1024 * 1024],
        r: &'__this &'b mut [&'a mut T; SIZE],
        _pin: ::core::pin::Pin<&'__this PhantomPinned>,
        ___pin_phantom_data: ::core::marker::PhantomData<&'__this Foo<'a, 'b, T, SIZE>>,
    }
    impl<'a, 'b: 'a, T: Bar<'b> + ?Sized + 'a, const SIZE: usize> Foo<'a, 'b, T, SIZE>
    where
        T: Bar<'a, 1>,
    {
        /// Pin-projects all fields of `Self`.
        ///
        /// These fields are structurally pinned:
        /// - `_pin`
        ///
        /// These fields are **not** structurally pinned:
        /// - `array`
        /// - `r`
        #[inline]
        fn project<'__this>(
            self: ::core::pin::Pin<&'__this mut Self>,
        ) -> __Projection<'__this, 'a, 'b, T, SIZE> {
            let this = unsafe { ::core::pin::Pin::get_unchecked_mut(self) };
            __Projection {
                array: &mut this.array,
                r: &mut this.r,
                _pin: unsafe { ::core::pin::Pin::new_unchecked(&mut this._pin) },
                __this: ::core::marker::PhantomData,
            }
        }
        /// Pin-projects all fields of `Self` with proper lifetime.
        ///
        /// These fields are structurally pinned:
        /// - `_pin`
        ///
        /// These fields are **not** structurally pinned:
        /// - `array`
        /// - `r`
        #[inline]
        fn with_project<'__this, R>(
            self: ::core::pin::Pin<&'__this mut Self>,
            f: impl ::core::ops::FnOnce(__ProjectionLt<'__this, 'a, 'b, T, SIZE>) -> R,
        ) -> R {
            let this = unsafe { ::core::pin::Pin::get_unchecked_mut(self) };
            f(__ProjectionLt {
                array: &mut this.array,
                r: &mut this.r,
                _pin: unsafe { ::core::pin::Pin::new_unchecked(&mut this._pin) },
                ___pin_phantom_data: ::core::marker::PhantomData,
            })
        }
        /// Pin-projects all fields of `Self` from a shared reference with proper lifetime.
        ///
        /// These fields are structurally pinned:
        /// - `_pin`
        ///
        /// These fields are **not** structurally pinned:
        /// - `array`
        /// - `r`
        #[inline]
        fn with_project_ref<'__this, R>(
            self: ::core::pin::Pin<&'__this Self>,
            f: impl ::core::ops::FnOnce(__ProjectionRef<'__this, 'a, 'b, T, SIZE>) -> R,
        ) -> R {
            let this = ::core::pin::Pin::get_ref(self);
            f(__ProjectionRef {
                array: &this.array,
                r: &this.r,
                _pin: unsafe { ::core::pin::Pin::new_unchecked(&this._pin) },
                ___pin_phantom_data: ::core::marker::PhantomData,
            })
        }
    }
    #[doc(hidden)]
    #[allow(non_snake_case, explicit_outlives_requirements)]
    struct __PinDataLt<'a, 'b, T, const SIZE: usize = 0>
    where
        'b: 'a,
        T: Bar<'b> + ?Sized + 'a,
        T: Bar<'a, 1>,
    {
        array: ::pin_init::__internal::PhantomInvariant<[u8; 1024 * 1024]>,
        r: ::pin_init::__internal::PhantomInvariant<&'b mut [&'a mut T; SIZE]>,
        _pin: ::pin_init::__internal::PhantomInvariant<PhantomPinned>,
        __pin_phantom: ::core::marker::PhantomData<Foo<'a, 'b, T, SIZE>>,
    }
    impl<'a, 'b, T, const SIZE: usize> ::core::clone::Clone
    for __PinDataLt<'a, 'b, T, SIZE>
    where
        'b: 'a,
        T: Bar<'b> + ?Sized + 'a,
        T: Bar<'a, 1>,
    {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<'a, 'b, T, const SIZE: usize> ::core::marker::Copy
    for __PinDataLt<'a, 'b, T, SIZE>
    where
        'b: 'a,
        T: Bar<'b> + ?Sized + 'a,
        T: Bar<'a, 1>,
    {}
    #[allow(dead_code)]
    #[expect(clippy::missing_safety_doc)]
    impl<'a, 'b, T, const SIZE: usize> __PinDataLt<'a, 'b, T, SIZE>
    where
        'b: 'a,
        T: Bar<'b> + ?Sized + 'a,
        T: Bar<'a, 1>,
    {
        /// # Safety
        ///
        /// - `slot` is valid and properly aligned.
        /// - `(*slot).#field_name` is properly aligned.
        /// - `(*slot).#field_name` points to uninitialized and exclusively accessed
        ///   memory.
        #[allow(non_snake_case)]
        #[inline(always)]
        unsafe fn array(
            self,
            slot: *mut Foo<'a, 'b, T, SIZE>,
        ) -> ::pin_init::__internal::Slot<
            ::pin_init::__internal::Unpinned,
            [u8; 1024 * 1024],
        > {
            unsafe { ::pin_init::__internal::Slot::new(&raw mut (*slot).array as _) }
        }
        /// # Safety
        ///
        /// - `slot` is valid and properly aligned.
        /// - `(*slot).#field_name` is properly aligned.
        /// - `(*slot).#field_name` points to uninitialized and exclusively accessed
        ///   memory.
        #[allow(non_snake_case)]
        #[inline(always)]
        unsafe fn r(
            self,
            slot: *mut Foo<'a, 'b, T, SIZE>,
        ) -> ::pin_init::__internal::Slot<
            ::pin_init::__internal::Unpinned,
            &'b mut [&'a mut T; SIZE],
        > {
            unsafe { ::pin_init::__internal::Slot::new(&raw mut (*slot).r as _) }
        }
        /// # Safety
        ///
        /// - `slot` is valid and properly aligned.
        /// - `(*slot).#field_name` is properly aligned.
        /// - `(*slot).#field_name` points to uninitialized and exclusively accessed
        ///   memory.
        #[allow(non_snake_case)]
        #[inline(always)]
        unsafe fn _pin(
            self,
            slot: *mut Foo<'a, 'b, T, SIZE>,
        ) -> ::pin_init::__internal::Slot<
            ::pin_init::__internal::Pinned,
            PhantomPinned,
        > {
            unsafe { ::pin_init::__internal::Slot::new(&raw mut (*slot)._pin as _) }
        }
    }
    #[doc(hidden)]
    struct __ThePinData<'a, 'b: 'a, T: Bar<'b> + ?Sized + 'a, const SIZE: usize = 0>
    where
        T: Bar<'a, 1>,
    {
        __phantom: ::pin_init::__internal::PhantomInvariant<Foo<'a, 'b, T, SIZE>>,
    }
    impl<'a, 'b: 'a, T: Bar<'b> + ?Sized + 'a, const SIZE: usize> ::core::clone::Clone
    for __ThePinData<'a, 'b, T, SIZE>
    where
        T: Bar<'a, 1>,
    {
        #[inline]
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<'a, 'b: 'a, T: Bar<'b> + ?Sized + 'a, const SIZE: usize> ::core::marker::Copy
    for __ThePinData<'a, 'b, T, SIZE>
    where
        T: Bar<'a, 1>,
    {}
    impl<
        'a,
        'b: 'a,
        T: Bar<'b> + ?Sized + 'a,
        const SIZE: usize,
    > __ThePinData<'a, 'b, T, SIZE>
    where
        T: Bar<'a, 1>,
    {
        /// Type inference helper function.
        #[inline(always)]
        fn __make_closure<__F, __E>(self, f: __F) -> __F
        where
            __F: ::core::ops::FnOnce(
                *mut Foo<'a, 'b, T, SIZE>,
                __PinDataLt<'a, 'b, T, SIZE>,
            ) -> ::core::result::Result<::pin_init::__internal::InitOk, __E>,
        {
            f
        }
        #[inline(always)]
        fn __with_lt(self) -> __PinDataLt<'a, 'b, T, SIZE> {
            unsafe { ::core::mem::zeroed() }
        }
    }
    #[doc(hidden)]
    unsafe impl<
        'a,
        'b: 'a,
        T: Bar<'b> + ?Sized + 'a,
        const SIZE: usize,
    > ::pin_init::__internal::HasPinData for Foo<'a, 'b, T, SIZE>
    where
        T: Bar<'a, 1>,
    {
        type PinData = __ThePinData<'a, 'b, T, SIZE>;
        #[inline]
        fn __pin_data(_: ::pin_init::__internal::InitData<Self>) -> Self::PinData {
            __ThePinData {
                __phantom: ::pin_init::__internal::PhantomInvariant::new(),
            }
        }
    }
    #[allow(dead_code, non_snake_case)]
    struct __Unpin<'a, 'b: 'a, T: Bar<'b> + ?Sized + 'a, const SIZE: usize = 0>
    where
        T: Bar<'a, 1>,
    {
        __phantom: ::pin_init::__internal::PhantomInvariant<Foo<'a, 'b, T, SIZE>>,
        _pin: PhantomPinned,
    }
    #[doc(hidden)]
    impl<'a, 'b: 'a, T: Bar<'b> + ?Sized + 'a, const SIZE: usize> ::core::marker::Unpin
    for Foo<'a, 'b, T, SIZE>
    where
        for<'__dummy> __Unpin<'a, 'b, T, SIZE>: ::core::marker::Unpin,
        T: Bar<'a, 1>,
    {}
    impl<'a, 'b: 'a, T: Bar<'b> + ?Sized + 'a, const SIZE: usize> ::core::ops::Drop
    for Foo<'a, 'b, T, SIZE>
    where
        T: Bar<'a, 1>,
    {
        fn drop(&mut self) {
            let pinned = unsafe { ::core::pin::Pin::new_unchecked(self) };
            let token = unsafe { ::pin_init::__internal::OnlyCallFromDrop::new() };
            ::pin_init::PinnedDrop::drop(pinned, token);
        }
    }
};
unsafe impl<
    'a,
    'b: 'a,
    T: Bar<'b> + ?Sized + 'a,
    const SIZE: usize,
> ::pin_init::PinnedDrop for Foo<'a, 'b, T, SIZE>
where
    T: Bar<'b, 1>,
{
    fn drop(self: Pin<&mut Self>, _: ::pin_init::__internal::OnlyCallFromDrop) {
        let me = unsafe { Pin::get_unchecked_mut(self) };
        for t in &mut *me.r {
            Bar::<'a, 1>::bar(*t);
        }
    }
}
fn main() {}
