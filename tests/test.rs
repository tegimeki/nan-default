#[cfg(test)]
mod test {
    use nan_default::NanDefault;

    #[derive(NanDefault)]
    struct Data {
        a: f32,
        b: f64,
        c: i32,
    }

    #[test]
    fn all_defaults() {
        let d = Data::default();
        assert!(d.a.is_nan());
        assert!(d.b.is_nan());
        assert!(d.c == 0);
    }

    #[test]
    fn some_defaults() {
        let d = Data {
            c: 33,
            ..Default::default()
        };
        assert!(d.a.is_nan());
        assert!(d.b.is_nan());
        assert!(d.c == 33);
    }

    #[test]
    fn no_defaults() {
        let d = Data {
            a: 1.0,
            b: 2.0,
            c: 33,
        };
        assert!(d.a == 1.0);
        assert!(d.b == 2.0);
        assert!(d.c == 33);
    }
}
