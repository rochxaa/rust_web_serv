use actix_files::{Files, NamedFile};
use actix_web::{web, App, HttpResponse, HttpServer, Responder, http::header};
use mysql::*;
use mysql::prelude::*;
use serde::Deserialize;
use std::path::PathBuf;

// Estruturas para desserializar formulários
#[derive(Deserialize)]
struct Cadastro {
    usuario: String,
    email: String,
    senha: String,
    confirmar: String,
}

#[derive(Deserialize)]
struct Login {
    usuario: String,
    senha: String,
}

// Conexão com MariaDB
fn conectar_banco() -> PooledConn {
    let url = "mysql://rustuser:19022002@localhost:3306/rust_web"; // ajuste root/senha
    let pool = Pool::new(url).expect("Erro ao conectar no banco");
    pool.get_conn().expect("Erro ao abrir conexão")
}

// --------------------- ROTAS ---------------------

// GET / -> login.html
async fn login_page() -> actix_web::Result<NamedFile> {
    Ok(NamedFile::open("./static/pages/login.html")?)
}

// GET /cadastro -> cadastro.html
async fn cadastro_page() -> actix_web::Result<NamedFile> {
    Ok(NamedFile::open("./static/pages/cadastro.html")?)
}

// GET /bemvindo -> bemvindo.html
async fn bemvindo_page() -> actix_web::Result<NamedFile> {
    Ok(NamedFile::open("./static/pages/bemvindo.html")?)
}

// POST /cadastro
async fn cadastrar(form: web::Form<Cadastro>) -> impl Responder {
    if form.senha != form.confirmar {
        return HttpResponse::BadRequest().body("Senhas não conferem!");
    }

    let mut conn = conectar_banco();
    conn.exec_drop(
        "INSERT INTO usuarios (usuario, email, senha) VALUES (:usuario, :email, :senha)",
        params! {
            "usuario" => &form.usuario,
            "email" => &form.email,
            "senha" => &form.senha,
        },
    ).expect("Erro ao inserir no banco");

    // Redireciona para login
    HttpResponse::Found()
        .insert_header((header::LOCATION, "/"))
        .finish()
}

// POST /login
async fn login(form: web::Form<Login>) -> impl Responder {
    let mut conn = conectar_banco();

    let result: Option<(String, String)> = conn.exec_first(
        "SELECT usuario, senha FROM usuarios WHERE usuario=:usuario",
        params! {"usuario" => &form.usuario},
    ).expect("Erro na consulta");

    if let Some((_usuario, senha_db)) = result {
        if senha_db == form.senha {
            // Redireciona para bemvindo
            HttpResponse::Found()
                .insert_header((header::LOCATION, "/bemvindo"))
                .finish()
        } else {
            HttpResponse::Unauthorized().body("Senha incorreta!")
        }
    } else {
        HttpResponse::Unauthorized().body("Usuário não encontrado!")
    }
}

// --------------------- SERVIDOR ---------------------

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Servidor rodando em http://127.0.0.1:8080");

    HttpServer::new(|| {
        App::new()
            // Servir CSS e outros arquivos estáticos
            .service(Files::new("/static", "./static").show_files_listing())
            // Rotas GET para páginas
            .route("/", web::get().to(login_page))
            .route("/cadastro", web::get().to(cadastro_page))
            .route("/bemvindo", web::get().to(bemvindo_page))
            // Rotas POST para formulários
            .route("/cadastro", web::post().to(cadastrar))
            .route("/login", web::post().to(login))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
