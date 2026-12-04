#[macro_export]
macro_rules! year {
    ($($x:ident),+) => {
        $(
            mod $x;
        )+

        pub fn solutions() -> crate::util::solver::YearSolvers {
            let mut i = 0;
            let mut ret = crate::util::solver::YearSolvers::new();
            $(
                i += 1;
                ret.insert(i, $x::run);
            )+
            ret
        }
    }
}
