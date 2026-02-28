use crate::cli::GlobalArgs;

pub struct AppContext {}

impl AppContext {
    pub fn new(_context: GlobalArgs) -> anyhow::Result<Self> {
        Ok(AppContext {})
    }
}
