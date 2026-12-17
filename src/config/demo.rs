use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct DemoConfig {
    #[env("DEMO_LOGIN_ENABLED", default = false)]
    pub login_enabled: bool,
    #[env("SEED_TESTRUN_PASSWORD", default = "oktavian.10")]
    pub seed_testrun_password: String,
}
