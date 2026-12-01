pub mod server {
    wit_bindgen::generate!({
        path: "../../wit/api", world: "server-mod", generate_all,
        pub_export_macro: true, export_macro_name: "export_server",
    });
}

pub mod client {
    wit_bindgen::generate!({
        path: "../../wit/api", world: "client-mod", generate_all,
        pub_export_macro: true, export_macro_name: "export_client",
    });
}
