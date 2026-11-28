#[test]
fn recorded_cases() {
    trycmd::TestCases::new()
        .register_bin(
            "build_tokens",
            std::path::Path::new(env!("CARGO_BIN_EXE_build_tokens")),
        )
        .case("../app-cases/*.toml");
}
