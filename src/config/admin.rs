use laravel::config::Section;

#[derive(Clone, Section)]
pub struct AdminBootstrap {
    #[env("ADMIN_NAME", default = "Restaurant Admin")]
    pub name: String,
    #[env("ADMIN_EMAIL")]
    pub email: Option<String>,
    #[env("ADMIN_PASSWORD")]
    pub password: Option<String>,
}
