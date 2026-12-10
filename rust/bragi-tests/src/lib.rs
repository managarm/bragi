// Kept no_std so that the generated bindings are compiled against the core
// prelude only, which is what no_std users of bragi see. The bindings are not
// restricted to cfg(test) such that they are also built without std linked.
#![no_std]

#[cfg_attr(test, macro_use)]
extern crate alloc;
#[cfg(test)]
extern crate std;

bragi::include_binding! {
    mod arrays_bragi = "arrays.rs",
    mod basic_bragi = "basic.rs",
    mod empty_bragi = "empty.rs",
    mod enums_bragi = "enums.rs",
    mod group_bragi = "group.rs",
    mod preamble_bragi = "preamble.rs",
    mod structs_bragi = "struct.rs",
    mod using_bragi = "using.rs",
    mod varint_bragi = "varint.rs",
    mod bitfield_bragi = "bitfield.rs",
}

#[cfg(test)]
mod reader {
    #[test]
    fn oversized_string() {
        // A string that claims to be u64::MAX bytes long.
        let buffer = [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, b'x'];

        let err = bragi::Reader::new(&buffer).read_string().unwrap_err();
        assert_eq!(err, bragi::Error::UnexpectedEof);
    }
}

#[cfg(test)]
mod arrays {
    use super::arrays_bragi::*;

    use bragi::Message;

    #[test]
    fn test1() -> bragi::Result<()> {
        let msg = Test1::new(vec![0xDE, 0xAD, 0xBE, 0xEF]);

        assert_eq!(Test1::MESSAGE_ID, 1);
        assert_eq!(Test1::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test1 = bragi::head_from_bytes(&buffer)?;

        assert_eq!(msg.arr(), &[0xDE, 0xAD, 0xBE, 0xEF]);

        Ok(())
    }

    #[test]
    fn test2() -> bragi::Result<()> {
        let msg = Test2::new([0xDE, 0xAD, 0xBE, 0xEF, 0xFF]);

        assert_eq!(Test2::MESSAGE_ID, 2);
        assert_eq!(Test2::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test2 = bragi::head_from_bytes(&buffer)?;

        assert_eq!(msg.arr(), &[0xDE, 0xAD, 0xBE, 0xEF, 0xFF]);

        Ok(())
    }

    #[test]
    fn test3() -> bragi::Result<()> {
        let msg = Test3::new(vec![
            vec![0xDE, 0xAD, 0xBE, 0xEF],
            vec![0xCA, 0xFE, 0xBA, 0xBE],
            vec![0xB1, 0x6B, 0x00, 0xB5],
        ]);

        assert_eq!(Test3::MESSAGE_ID, 3);
        assert_eq!(Test3::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test3 = bragi::head_from_bytes(&buffer)?;

        assert_eq!(msg.arr().len(), 3);
        assert_eq!(msg.arr()[0], &[0xDE, 0xAD, 0xBE, 0xEF]);
        assert_eq!(msg.arr()[1], &[0xCA, 0xFE, 0xBA, 0xBE]);
        assert_eq!(msg.arr()[2], &[0xB1, 0x6B, 0x00, 0xB5]);

        Ok(())
    }

    #[test]
    fn test4() -> bragi::Result<()> {
        let msg = Test4::new(
            vec![
                [0xDE, 0xAD, 0xBE, 0xEF, 0xFF],
                [0xCA, 0xFE, 0xBA, 0xBE, 0xFF],
                [0xB1, 0x6B, 0x00, 0xB5, 0xFF],
            ],
            [
                vec![0xDE, 0xAD, 0xBE, 0xEF],
                vec![0xCA, 0xFE, 0xBA, 0xBE],
                vec![0xB1, 0x6B, 0x00, 0xB5],
                vec![],
                vec![],
            ],
        );

        assert_eq!(Test4::MESSAGE_ID, 4);
        assert_eq!(Test4::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test4 = bragi::head_from_bytes(&buffer)?;

        assert_eq!(msg.arr1().len(), 3);
        assert_eq!(msg.arr1()[0], [0xDE, 0xAD, 0xBE, 0xEF, 0xFF]);
        assert_eq!(msg.arr1()[1], [0xCA, 0xFE, 0xBA, 0xBE, 0xFF]);
        assert_eq!(msg.arr1()[2], [0xB1, 0x6B, 0x00, 0xB5, 0xFF]);
        assert_eq!(msg.arr2().len(), 5);
        assert_eq!(msg.arr2()[0], &[0xDE, 0xAD, 0xBE, 0xEF]);
        assert_eq!(msg.arr2()[1], &[0xCA, 0xFE, 0xBA, 0xBE]);
        assert_eq!(msg.arr2()[2], &[0xB1, 0x6B, 0x00, 0xB5]);
        assert_eq!(msg.arr2()[3], &[]);
        assert_eq!(msg.arr2()[4], &[]);

        Ok(())
    }

    #[test]
    fn test5() -> bragi::Result<()> {
        let msg = Test5::new([
            [0xDE, 0xAD, 0xBE, 0xEF],
            [0xCA, 0xFE, 0xBA, 0xBE],
            [0xB1, 0x6B, 0x00, 0xB5],
            [0xDE, 0xAD, 0xBE, 0xEF],
        ]);

        assert_eq!(Test5::MESSAGE_ID, 5);
        assert_eq!(Test5::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test5 = bragi::head_from_bytes(&buffer)?;

        assert_eq!(
            msg.arr(),
            &[
                [0xDE, 0xAD, 0xBE, 0xEF],
                [0xCA, 0xFE, 0xBA, 0xBE],
                [0xB1, 0x6B, 0x00, 0xB5],
                [0xDE, 0xAD, 0xBE, 0xEF],
            ]
        );

        Ok(())
    }
}

#[cfg(test)]
mod array_bounds {
    use super::arrays_bragi::*;

    #[test]
    fn oversized_dynamic_array() -> bragi::Result<()> {
        let msg = Test1::new(vec![0xDE, 0xAD, 0xBE, 0xEF]);
        let buffer = bragi::head_to_bytes(&msg)?;

        // Replace the length of the array (4, encoded as a one-byte varint)
        // by u64::MAX.
        let at = buffer
            .windows(2)
            .position(|w| w == [2 * 4 + 1, 0xDE])
            .unwrap();
        let mut bogus = buffer[..at].to_vec();
        bogus.extend_from_slice(&[0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        bogus.extend_from_slice(&buffer[at + 1..]);

        let err = bragi::head_from_bytes::<Test1>(&bogus).unwrap_err();
        assert_eq!(err, bragi::Error::UnexpectedEof);

        Ok(())
    }

    #[test]
    fn oversized_fixed_array() -> bragi::Result<()> {
        let msg = Test4::new(
            vec![[1, 2, 3, 4, 5]],
            [vec![], vec![], vec![], vec![], vec![]],
        );
        let mut buffer = bragi::head_to_bytes(&msg)?;

        // Two head pointers follow the preamble, then arr1's outer length and
        // the inner length of its first element.
        assert_eq!(buffer[11], 2 * 5 + 1);
        buffer[11] = 2 * 9 + 1;

        let err = bragi::head_from_bytes::<Test4>(&buffer).unwrap_err();
        assert_eq!(err, bragi::Error::ArrayTooLong);

        Ok(())
    }
}

#[cfg(test)]
mod basic {
    use super::basic_bragi::*;

    use bragi::Message;

    #[test]
    fn oversized_head() -> bragi::Result<()> {
        let msg = Test::new(0, 0, "x".repeat(Test::HEAD_SIZE));

        assert!(msg.size_of_head() > Test::HEAD_SIZE);

        let err = bragi::head_to_bytes(&msg).unwrap_err();
        assert_eq!(err, bragi::Error::HeadTooLarge);

        Ok(())
    }

    #[test]
    fn truncated_head() -> bragi::Result<()> {
        let msg = Test::new(0xDEADBEEF, 0xDEADBEEFCAFEBABE, "Hello, world!".into());
        let buffer = bragi::head_to_bytes(&msg)?;

        // Cut the head off in the middle of the string.
        let err = bragi::head_from_bytes::<Test>(&buffer[..buffer.len() - 4]).unwrap_err();
        assert_eq!(err, bragi::Error::UnexpectedEof);

        Ok(())
    }

    #[test]
    fn head_into_slice() -> bragi::Result<()> {
        let msg = Test::new(0xDEADBEEF, 0xDEADBEEFCAFEBABE, "Hello, world!".into());
        let expected = bragi::head_to_bytes(&msg)?;

        assert_eq!(expected.len(), msg.size_of_head());

        // A buffer that is larger than the head is only written at its start.
        let mut buffer = [0xAAu8; Test::HEAD_SIZE];
        bragi::write_head(&mut buffer, &msg)?;

        assert_eq!(&buffer[..expected.len()], &expected[..]);
        assert!(buffer[expected.len()..].iter().all(|&byte| byte == 0xAA));

        // A buffer that is too small is an error, not a truncated message.
        let err = bragi::write_head(&mut buffer[..expected.len() - 1], &msg).unwrap_err();
        assert_eq!(err, bragi::Error::BufferTooSmall);

        Ok(())
    }

    #[test]
    fn basic_test() -> bragi::Result<()> {
        let mut msg = Test::new(0xDEADBEEF, 0xDEADBEEFCAFEBABE, "Hello, world!".into());

        msg.set_d(1337);
        msg.set_e(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 0]);

        assert_eq!(Test::MESSAGE_ID, 1);
        assert_eq!(Test::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test = bragi::head_from_bytes(&buffer)?;

        assert_eq!(msg.a(), 0xDEADBEEF);
        assert_eq!(msg.b(), 0xDEADBEEFCAFEBABE);
        assert_eq!(msg.c(), "Hello, world!");
        assert_eq!(msg.d(), Some(1337));
        assert_eq!(msg.e(), Some(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 0][..]));
        assert_eq!(msg.f(), None);

        Ok(())
    }
}

#[cfg(test)]
mod empty {
    use super::empty_bragi::*;

    use bragi::Message;

    #[test]
    fn empty_head() -> bragi::Result<()> {
        let msg = TestEmptyHead::new("Empty head".into());

        assert_eq!(TestEmptyHead::MESSAGE_ID, 1);
        assert_eq!(TestEmptyHead::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_head(), 8);
        assert!(msg.size_of_tail() > 0);

        let (head, tail) = bragi::head_tail_to_bytes(&msg)?;

        assert_eq!(head.len(), msg.size_of_head());
        assert_eq!(tail.len(), msg.size_of_tail());

        let msg: TestEmptyHead = bragi::head_tail_from_bytes(&head, &tail)?;

        assert_eq!(msg.foo(), "Empty head");

        Ok(())
    }

    #[test]
    fn empty_tail() -> bragi::Result<()> {
        let msg = TestEmptyTail::new("Empty tail".into());

        assert_eq!(TestEmptyTail::MESSAGE_ID, 2);
        assert_eq!(TestEmptyTail::HEAD_SIZE, 128);
        assert!(msg.size_of_head() > 8);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: TestEmptyTail = bragi::head_from_bytes(&buffer)?;

        assert_eq!(msg.foo(), "Empty tail");

        Ok(())
    }

    #[test]
    fn no_tail() -> bragi::Result<()> {
        let msg = TestNoTail::new("No tail".into());

        assert_eq!(TestNoTail::MESSAGE_ID, 3);
        assert_eq!(TestNoTail::HEAD_SIZE, 128);
        assert!(msg.size_of_head() > 8);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: TestNoTail = bragi::head_from_bytes(&buffer)?;

        assert_eq!(msg.foo(), "No tail");

        Ok(())
    }

    #[test]
    fn empty_message() -> bragi::Result<()> {
        let msg = TestEmptyMessage::new();

        assert_eq!(TestEmptyMessage::MESSAGE_ID, 4);
        assert_eq!(TestEmptyMessage::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_head(), 8);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let _msg: TestEmptyMessage = bragi::head_from_bytes(&buffer)?;

        Ok(())
    }
}

#[cfg(test)]
mod enums {
    use super::enums_bragi::*;

    use bragi::Message;

    #[test]
    fn enums_test() -> bragi::Result<()> {
        let msg = Test::new(
            Foo::D,
            Bar::E,
            vec![Foo::D, Foo::A, Foo::F, Foo::B],
            [Bar::E, Bar::B, Bar::A, Bar::C],
        );

        assert_eq!(Test::MESSAGE_ID, 1);
        assert_eq!(Test::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 0);

        assert_eq!(Foo::A as u8, 1);
        assert_eq!(Foo::B as u8, 2);
        assert_eq!(Foo::C as u8, 4);
        assert_eq!(Foo::D as u8, 5);
        assert_eq!(Foo::E as u8, 6);
        assert_eq!(Foo::F as u8, 7);

        assert_eq!(Bar::A.value(), 1);
        assert_eq!(Bar::B.value(), 2);
        assert_eq!(Bar::C.value(), 4);
        assert_eq!(Bar::D.value(), 2);
        assert_eq!(Bar::E.value(), 3);
        assert_eq!(Bar::F.value(), 4);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test = bragi::head_from_bytes(&buffer)?;

        assert_eq!(msg.foo(), Foo::D);
        assert_eq!(msg.bar(), Bar::E);
        assert_eq!(msg.foos(), &[Foo::D, Foo::A, Foo::F, Foo::B]);
        assert_eq!(msg.bars(), &[Bar::E, Bar::B, Bar::A, Bar::C]);

        Ok(())
    }

    #[test]
    fn nested_test() -> bragi::Result<()> {
        let nested = Nested::new(
            Bar::E,
            vec![Bar::A, Bar::C, Bar::F],
            Baz::B,
            vec![Baz::A, Baz::B],
            Foo::C,
            vec![Foo::A, Foo::F],
        );
        let msg = Test2::new(nested);

        let buffer = bragi::head_to_bytes(&msg)?;

        // The encoding is pinned so that a divergence between the C++ and Rust
        // generators shows up as a test failure rather than on the wire.
        assert_eq!(
            buffer,
            [
                0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x09, 0x03, 0x07, 0x01, 0x04, 0x04,
                0x02, 0x40, 0x05, 0x03, 0x02, 0x40, 0x09, 0x05, 0x03, 0x0f
            ]
        );

        let msg: Test2 = bragi::head_from_bytes(&buffer)?;
        let nested = msg.nested();

        assert_eq!(nested.bar(), Bar::E);
        assert_eq!(nested.bars(), &[Bar::A, Bar::C, Bar::F]);
        assert_eq!(nested.baz(), Baz::B);
        assert_eq!(nested.bazs(), &[Baz::A, Baz::B]);
        assert_eq!(nested.foo(), Foo::C);
        assert_eq!(nested.foos(), &[Foo::A, Foo::F]);

        Ok(())
    }

    #[test]
    fn invalid_enum_test() -> bragi::Result<()> {
        let msg = Test::new(Foo::D, Bar::E, vec![], [Bar::A; 4]);
        let mut buffer = bragi::head_to_bytes(&msg)?;

        // `foo` is the first head member, so it starts right after the preamble.
        buffer[8] = 99;

        let err = bragi::head_from_bytes::<Test>(&buffer).unwrap_err();
        assert_eq!(err, bragi::Error::InvalidEnumValue);

        Ok(())
    }

    #[test]
    fn invalid_enum_in_dynamic_part_test() -> bragi::Result<()> {
        let nested = Nested::new(
            Bar::E,
            vec![Bar::A, Bar::C, Bar::F],
            Baz::B,
            vec![Baz::A, Baz::B],
            Foo::C,
            vec![Foo::A, Foo::F],
        );
        let mut buffer = bragi::head_to_bytes(&Test2::new(nested))?;

        // `foo` is a varint inside the struct body; 63 is not a Foo value.
        assert_eq!(buffer[20], (2 * (Foo::C as u8) + 1));
        buffer[20] = 2 * 63 + 1;

        let err = bragi::head_from_bytes::<Test2>(&buffer).unwrap_err();
        assert_eq!(err, bragi::Error::InvalidEnumValue);

        Ok(())
    }
}

#[cfg(test)]
mod group {
    use super::group_bragi::*;

    use bragi::Message;

    #[test]
    fn group_test() {
        assert_eq!(Test1::MESSAGE_ID, 1);
        assert_eq!(Test2::MESSAGE_ID, 1);
        assert_eq!(Test3::MESSAGE_ID, 1);
    }
}

#[cfg(test)]
mod preamble {
    use super::preamble_bragi::*;

    use bragi::Message;

    #[test]
    fn test_foo() -> bragi::Result<()> {
        let msg = Foo::new("Hello...".into());

        assert_eq!(Foo::MESSAGE_ID, 1);
        assert_eq!(Foo::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let preamble = bragi::preamble_from_bytes(&buffer)?;

        assert_eq!(preamble.id(), Foo::MESSAGE_ID);
        assert_eq!(preamble.tail_size(), 0);

        let msg: Foo = bragi::head_from_bytes(&buffer)?;

        assert_eq!(msg.foo(), "Hello...");

        Ok(())
    }

    #[test]
    fn test_bar() -> bragi::Result<()> {
        let msg = Bar::new("..world!".into(), 123456789);

        assert_eq!(Bar::MESSAGE_ID, 2);
        assert_eq!(Bar::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 4);

        let (head, tail) = bragi::head_tail_to_bytes(&msg)?;
        let preamble = bragi::preamble_from_bytes(&head)?;

        assert_eq!(preamble.id(), Bar::MESSAGE_ID);
        assert_eq!(preamble.tail_size(), 4);

        let msg: Bar = bragi::head_tail_from_bytes(&head, &tail)?;

        assert_eq!(msg.bar(), "..world!");
        assert_eq!(msg.baz(), 123456789);

        Ok(())
    }
}

#[cfg(test)]
mod structs {
    use super::structs_bragi::*;

    use bragi::Message;

    #[test]
    fn test1() -> bragi::Result<()> {
        let foo = Foo::new(
            "Hello".into(),
            0xDEADBEEFCAFEBABE,
            0xDEADBEEF,
            vec![1, 2, 3, 4],
        );
        let msg = Test1::new(foo);

        assert_eq!(Test1::MESSAGE_ID, 1);
        assert_eq!(Test1::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test1 = bragi::head_from_bytes(&buffer)?;
        let foo = msg.foo();

        assert_eq!(foo.a(), "Hello");
        assert_eq!(foo.b(), 0xDEADBEEFCAFEBABE);
        assert_eq!(foo.c(), 0xDEADBEEF);
        assert_eq!(foo.d(), &[1, 2, 3, 4]);

        Ok(())
    }

    #[test]
    fn test2() -> bragi::Result<()> {
        let bar1 = Bar::new("Hello".into(), 1);
        let bar2 = Bar::new("World".into(), 2);
        let msg = Test2::new(vec![bar1, bar2]);

        assert_eq!(Test2::MESSAGE_ID, 2);
        assert_eq!(Test2::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test2 = bragi::head_from_bytes(&buffer)?;
        let bars = msg.bars();

        assert_eq!(bars.len(), 2);
        assert_eq!(bars[0].a(), "Hello");
        assert_eq!(bars[1].a(), "World");
        assert_eq!(bars[0].b(), 1);
        assert_eq!(bars[1].b(), 2);

        Ok(())
    }

    #[test]
    fn test3() -> bragi::Result<()> {
        let bar = Bar::new("Hello".into(), 1);
        let foo1 = Foo::new(
            "World".into(),
            0xDEADBEEFCAFEBABE,
            0xDEADBEEF,
            vec![1, 2, 3, 4],
        );
        let foo2 = Foo::new(
            "Testing".into(),
            1234567801234567890,
            0xCAFEBABE,
            vec![5, 6, 7, 8],
        );
        let baz = Baz::new(bar, vec![foo1, foo2]);
        let msg = Test3::new(baz);

        assert_eq!(Test3::MESSAGE_ID, 3);
        assert_eq!(Test3::HEAD_SIZE, 128);
        assert_eq!(msg.size_of_tail(), 0);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test3 = bragi::head_from_bytes(&buffer)?;
        let baz = msg.baz();
        let bar = baz.bar();
        let foos = baz.foos();

        assert_eq!(bar.a(), "Hello");
        assert_eq!(bar.b(), 1);
        assert_eq!(foos.len(), 2);
        assert_eq!(foos[0].a(), "World");
        assert_eq!(foos[1].a(), "Testing");
        assert_eq!(foos[0].b(), 0xDEADBEEFCAFEBABE);
        assert_eq!(foos[1].b(), 1234567801234567890);
        assert_eq!(foos[0].c(), 0xDEADBEEF);
        assert_eq!(foos[1].c(), 0xCAFEBABE);
        assert_eq!(foos[0].d(), &[1, 2, 3, 4]);
        assert_eq!(foos[1].d(), &[5, 6, 7, 8]);

        Ok(())
    }

    #[test]
    fn test4() -> bragi::Result<()> {
        let foo = Foo::new(
            "Hello".into(),
            0xDEADBEEFCAFEBABE,
            0xDEADBEEF,
            vec![1, 2, 3, 4],
        );
        let msg = Test4::new(foo, "World".into());

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test4 = bragi::head_from_bytes(&buffer)?;

        assert_eq!(msg.foo().a(), "Hello");
        assert_eq!(msg.s(), "World");

        Ok(())
    }

    #[test]
    fn test5() -> bragi::Result<()> {
        let bar = Bar::new("Hello".into(), 1);
        let msg = Test5::new(0xDEADBEEF, bar, "World".into());

        let (head, tail) = bragi::head_tail_to_bytes(&msg)?;
        let msg: Test5 = bragi::head_tail_from_bytes(&head, &tail)?;

        assert_eq!(msg.x(), 0xDEADBEEF);
        assert_eq!(msg.bar().a(), "Hello");
        assert_eq!(msg.bar().b(), 1);
        assert_eq!(msg.s(), "World");

        Ok(())
    }
}

#[cfg(test)]
mod varint {
    use super::varint_bragi::*;

    #[test]
    fn test1() -> bragi::Result<()> {
        let values = Values::new(1 << 48, 1 << 49, (1 << 56) - 1, 1 << 56, -1);
        let msg = Test1::new(values);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test1 = bragi::head_from_bytes(&buffer)?;
        let values = msg.values();

        assert_eq!(values.seven_bytes(), 1 << 48);
        assert_eq!(values.eight_bytes_low(), 1 << 49);
        assert_eq!(values.eight_bytes_high(), (1 << 56) - 1);
        assert_eq!(values.nine_bytes(), 1 << 56);
        assert_eq!(values.negative(), -1);

        Ok(())
    }
}

#[cfg(test)]
mod bitfield {
    use super::bitfield_bragi::*;

    #[test]
    fn test1() -> bragi::Result<()> {
        let holder = Holder::new(
            Flags8::A | Flags8::C,
            Flags32::D | Flags32::E,
            Flags64::F | Flags64::G,
        );
        let msg = Test1::new(Flags8::B, Flags32::E, Flags64::G, holder);

        let buffer = bragi::head_to_bytes(&msg)?;
        let msg: Test1 = bragi::head_from_bytes(&buffer)?;

        assert_eq!(msg.f8(), Flags8::B);
        assert_eq!(msg.f32(), Flags32::E);
        assert_eq!(msg.f64(), Flags64::G);
        assert_eq!(msg.holder().f8(), Flags8::A | Flags8::C);
        assert_eq!(msg.holder().f32(), Flags32::D | Flags32::E);
        assert_eq!(msg.holder().f64(), Flags64::F | Flags64::G);

        Ok(())
    }
}
