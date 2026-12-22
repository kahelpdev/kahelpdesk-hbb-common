fn main() {
    kahelp_check_build_env();
    let out_dir = format!("{}/protos", std::env::var("OUT_DIR").unwrap());

    std::fs::create_dir_all(&out_dir).unwrap();

    protobuf_codegen::Codegen::new()
        .pure()
        .out_dir(out_dir)
        .inputs(["protos/rendezvous.proto"])
        .include("protos")
        .customize(protobuf_codegen::Customize::default().tokio_bytes(true))
        .run()
        .expect("Codegen failed.");
}

// kahelp!Desk: valida os valores embutidos no cliente.
// Em release qualquer problema interrompe o build; em debug vira aviso.
fn kahelp_check_build_env() {
    // Declarar rerun-if-* desliga a deteccao padrao do Cargo: protos precisa constar aqui.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=protos");
    let mut problems: Vec<String> = Vec::new();
    for name in ["RENDEZVOUS_SERVER", "RS_PUB_KEY", "API_SERVER"] {
        println!("cargo:rerun-if-env-changed={}", name);
        let value = std::env::var(name).unwrap_or_default();
        if let Some(reason) = kahelp_env_problem(name, &value) {
            problems.push(format!("{}: {}", name, reason));
        }
    }
    if problems.is_empty() {
        return;
    }
    if std::env::var("PROFILE").map_or(false, |profile| profile == "release") {
        panic!("kahelp!Desk: build de release recusado. {}", problems.join("; "));
    }
    for problem in problems {
        println!("cargo:warning=kahelp!Desk: {}", problem);
    }
}

fn kahelp_env_problem(name: &str, value: &str) -> Option<&'static str> {
    if value.is_empty() {
        return Some("valor ausente");
    }
    if value.chars().any(char::is_whitespace) {
        return Some("contem espaco ou quebra de linha");
    }
    let lower = value.to_lowercase();
    if lower.contains("rustdesk.com") {
        return Some("aponta para a infraestrutura do upstream");
    }
    match name {
        "RENDEZVOUS_SERVER" => {
            let host = lower.split(':').next().unwrap_or_default();
            if lower.contains('/') || lower.contains(',') || !host.contains('.') {
                Some("informe um unico host, sem protocolo nem caminho")
            } else if host.parse::<std::net::IpAddr>().is_ok() {
                Some("use um nome DNS, nao um endereco IP")
            } else {
                None
            }
        }
        "RS_PUB_KEY" => {
            let body = value.strip_suffix('=').unwrap_or_default();
            let base64 = |c: char| c.is_ascii_alphanumeric() || c == '+' || c == '/';
            if body.len() != 43 || !body.chars().all(base64) {
                Some("esperada chave publica Ed25519 em Base64, com 44 caracteres")
            } else if value.starts_with("OeVuKk5n") {
                Some("chave publica do upstream")
            } else {
                None
            }
        }
        _ if !lower.starts_with("https://") => Some("a API precisa usar https://"),
        _ => None,
    }
}
