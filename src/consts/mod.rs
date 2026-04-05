use core::net::{Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6};

pub const WORDS_PER_PAGE: i64 = 1000;
pub static CSS_STYLES: &str = include_str!("../../templates/style.css");
pub const MAX_DEFINITION_LEN: usize = 2400;

pub static WORDLIST: &str = include_str!("./words_alpha.txt");
// pub(crate) static ACRONYMY_SAVE_DIR: &str = "acronymy-server";
pub static SAVE_DB_PATH: &str = {
    #[cfg(debug_assertions)]
    {
        dotenvy_macro::dotenv!("DATABASE_DEV_PATH")
    }

    #[cfg(not(debug_assertions))]
    {
        dotenvy_macro::dotenv!("DATABASE_PATH")
    }
};

pub const SOCKETS: [SocketAddr; 2] = if cfg!(any(debug_assertions, test)) {
    [
        SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 8080)),
        SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::LOCALHOST, 8080, 0, 0)),
    ]
} else {
    [
        SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 8080)),
        SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::UNSPECIFIED, 8080, 0, 0)),
    ]
};
