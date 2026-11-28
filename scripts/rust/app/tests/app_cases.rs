#[test]
fn recorded_cases() {
    trycmd::TestCases::new()
        .register_bin(
            "update_service_dumps",
            std::path::Path::new(env!("CARGO_BIN_EXE_update_service_dumps")),
        )
        .case("../app-cases/*.toml");
}
