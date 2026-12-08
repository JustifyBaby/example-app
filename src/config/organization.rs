use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Organization {
    #[env("CERTIFICATE_BELONG_ORGANIZE_KEY")]
    pub certificate_belong_organize_key: Option<String>,
}
