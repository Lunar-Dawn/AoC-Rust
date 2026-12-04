#[macro_export]
macro_rules! year {
    ($($module_name:ident),+) => {
        $(
            mod $module_name;
        )+

        pub fn solutions() -> crate::util::solver::YearSolvers {
            crate::util::solver::YearSolvers::from([
                $(
                    ($module_name::DAY, $module_name::run as crate::util::solver::Solver),
                )+
            ])
        }
    }
}
