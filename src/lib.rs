const fn alpha() -> usize {
    let x = 1;
    x
}

#[cfg(test)]
mod tests {
    use std::any::type_name_of_val;

    // A normal free function
    fn foo() {
        println!("hello from foo");
    }

    fn bar() {}

    fn call_fn<F: Fn()>(f: F) {
        f();
    }

    fn call_fnmut<F: FnMut()>(mut f: F) {
        f();
    }

    fn call_fnonce<F: FnOnce()>(f: F) {
        f();
    }

    #[test]
    fn test_function_item_and_pointer() {
        // ---------------------------------------------------------
        // FUNCTION ITEM
        // ---------------------------------------------------------
        //
        // `fi` is a *function item* (not a pointer).
        //
        // - Zero-sized type (ZST)
        // - Has a unique, unnameable type representing exactly `foo`
        // - Can only be stored with itself unless coerced
        // - Auto-coerces to `fn()` when needed
        //
        // ---------------------------------------------------------
        let fi = foo;

        println!("fi type: {}", type_name_of_val(&fi));
        assert_eq!(type_name_of_val(&fi), "function_closure_traits::tests::foo");
        assert_eq!(size_of_val(&fi), 0); // ZST → size = 0 bytes

        // ---------------------------------------------------------
        // FUNCTION POINTER
        // ---------------------------------------------------------
        //
        // Explicitly coercing to a function pointer:
        // `fn()` is a *pointer* type (one machine word)
        // ---------------------------------------------------------
        let fp: fn() = foo;

        assert_eq!(type_name_of_val(&fp), "fn()");
        assert_eq!(size_of_val(&fp), size_of::<usize>());
        // On 64-bit: fp size = 8 bytes

        // ---------------------------------------------------------
        // Arrays of function pointers work because they share a type.
        // ---------------------------------------------------------
        let fns: [fn(); 2] = [foo, bar];
        assert_eq!(fns.len(), 2);

        // ---------------------------------------------------------
        // Arrays of function items DO NOT work:
        //
        // ERROR: mismatched types
        // function items have different unique types:
        //   type-of(foo) ≠ type-of(bar)
        //
        // let items = [foo, bar]; // WILL NOT COMPILE
        //
        // ---------------------------------------------------------
        // Uncommenting will cause a compile error (as expected).
    }

    #[test]
    fn test_fn_pointer_vs_fn_trait() {
        // --------------------------------------------------------------------
        // 1. `fn()` → FUNCTION POINTER TYPE
        //
        // A function pointer contains:
        //   - a pointer to code
        //   - NO environment or captured variables
        //
        // Any function item (like `foo`) can *coerce* to `fn()`.
        // --------------------------------------------------------------------
        let fp: fn() = foo;

        assert_eq!(size_of_val(&fp), size_of::<usize>()); // pointer-sized
        println!("fp type: {}", type_name_of_val(&fp));

        // Can call the function pointer:
        fp();

        // --------------------------------------------------------------------
        // 2. `Fn()` → CALLABLE TRAIT
        //
        // Anything that can be called like `()`, e.g.:
        //   - function items
        //   - function pointers
        //   - closures
        //
        // `Fn()` is a TRAIT, not a type.
        // --------------------------------------------------------------------

        // A closure that captures nothing implements Fn()
        let closure_no_capture = || println!("no capture");
        closure_no_capture();

        // A closure that CAPTURES environment also implements Fn() if capture is immutable
        let x = 10;
        let closure_capture = || println!("x = {}", x);
        closure_capture();

        // Closures store captured variables → they have size > 0
        assert!(size_of_val(&closure_capture) > 0);

        // --------------------------------------------------------------------
        // 3. Evidence: closures are *not* function pointers
        //
        // This does NOT compile:
        //
        // let fp2: fn() = closure_capture;
        //
        // Because `fn()` cannot hold captured data.
        // --------------------------------------------------------------------
        // We demonstrate that only `foo` can coerce into fn():
        let fp2: fn() = foo;
        fp2();

        // --------------------------------------------------------------------
        // 4. Using a generic over `Fn()`: both fn() and closures work
        // --------------------------------------------------------------------
        fn call_it<F: Fn()>(f: F) {
            f();
        }

        // All of these work because they implement Fn()
        call_it(foo); // function item
        call_it(fp); // function pointer
        call_it(closure_no_capture); // closure
        call_it(closure_capture); // closure with capture

        // --------------------------------------------------------------------
        // 5. Type name differences (for clarity)
        // --------------------------------------------------------------------
        println!("foo item type: {}", type_name_of_val(&foo)); // something like: "fn() {tests::foo}"
        println!("closure type: {}", type_name_of_val(&closure_capture)); // closure struct
    }

    #[test]
    fn test_fn_fnmut_fnonce() {
        // ============================================================
        // 0. SUPER-TRAIT RELATIONSHIP
        //
        // Fn      ⊂ FnMut ⊂ FnOnce
        //
        // Meaning:
        //   - Anything that implements Fn also implements FnMut and FnOnce.
        //   - Anything that implements FnMut also implements FnOnce.
        //   - FnOnce is the most general / least restrictive.
        //
        // So the callability ordering is:
        //   Fn     → most restrictive, least power
        //   FnMut  → can mutate captures
        //   FnOnce → can consume captures
        // ============================================================

        // ============================================================
        // 1. Fn — closure that captures immutably
        //    Does NOT require mutating or moving captured variables.
        // ============================================================
        let a = 10;
        let fn_closure = || {
            // only READING `a`
            println!("Fn uses a = {}", a);
        };

        // Verify Fn()
        call_fn(fn_closure); // ok
        call_fnmut(fn_closure); // ok (Fn ⊂ FnMut)
        call_fnonce(fn_closure); // ok (Fn ⊂ FnOnce)

        println!("Fn closure type: {}", type_name_of_val(&fn_closure));
        assert!(size_of_val(&fn_closure) > 0);

        // ============================================================
        // 2. FnMut — closure that MUTATES its capture
        //    Requires &mut self to run, so only FnMut + FnOnce allowed.
        // ============================================================
        let mut b = 0;
        let mut fnmut_closure = || {
            b += 1; // MUTATING captured variable
            println!("FnMut: b = {}", b);
        };

        // call_fn(fnmut_closure);  // cannot satisfy Fn()
        call_fnmut(&mut fnmut_closure); // ok
        call_fnonce(fnmut_closure); // ok (FnMut ⊂ FnOnce)

        // ============================================================
        // 3. FnOnce — closure that MOVES captured variable
        //    Can only be invoked ONCE.
        // ============================================================
        let s = String::from("hello");
        let fnonce_closure = || {
            // Move occurs here → consumes `s`
            println!("FnOnce moved: {}", s);
            let _ = s;
        };

        // call_fn(fnonce_closure);     // ERROR: cannot be Fn
        // call_fnmut(fnonce_closure);  // ERROR: cannot be FnMut
        call_fnonce(fnonce_closure); // allowed ONLY in FnOnce

        // ============================================================
        // 4. Demonstrating that Fn is the MOST restrictive
        // ============================================================
        // Works only for closures that:
        //   - capture immutably
        //   - do not require mutable access
        //   - do not move values
        let c = 99;
        call_fn(|| println!("pure Fn closure: {}", c));
    }

    #[test]
    fn test_move_vs_non_move() {
        // ------------------------------------------------------------
        // 1. Non-move closure → borrows from outside → implements Fn
        // ------------------------------------------------------------
        let s = String::from("hello");

        let c1 = || {
            // This closure BORROWS `s`
            println!("non-move: {}", s);
        };

        // Because it only borrows, it implements Fn + FnMut + FnOnce
        call_fn(c1);
        call_fnmut(c1);
        call_fnonce(c1);

        // s is still usable
        assert_eq!(s, "hello");

        // ------------------------------------------------------------
        // 2. move closure → takes OWNERSHIP of s → FnOnce
        // ------------------------------------------------------------
        let s2 = String::from("world");

        let c2 = move || {
            // This closure OWNS s2 (captured by move)
            println!("move: {}", s2);
        };

        // Only FnOnce works (ownership consumed)
        call_fnonce(c2);

        // s2 cannot be used here (moved)
        // println!("{}", s2); // compile error
    }
}
