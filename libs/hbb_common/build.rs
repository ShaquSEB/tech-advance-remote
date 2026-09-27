fn main() {
    // Recompile when build-time branding/edition values change (option_env! is otherwise cached).
    for var in [
        "TAR_RENDEZVOUS_SERVER",
        "TAR_RS_PUB_KEY",
        "TAR_PRESET_PASSWORD",
        "TAR_CONN_TYPE",
    ] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    let out_dir = format!("{}/protos", std::env::var("OUT_DIR").unwrap());

    std::fs::create_dir_all(&out_dir).unwrap();

    protobuf_codegen::Codegen::new()
        .pure()
        .out_dir(out_dir)
        .inputs(["protos/rendezvous.proto", "protos/message.proto"])
        .include("protos")
        .customize(protobuf_codegen::Customize::default().tokio_bytes(true))
        .run()
        .expect("Codegen failed.");
}
