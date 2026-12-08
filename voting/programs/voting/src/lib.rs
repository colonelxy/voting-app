declare_id!("9asLxYdQC2438MvqjVgvTzwwhgjcHC1Ev9XYG6RMfGHe");

#[program]
pub mod voting {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        crate::instructions::initialize::handle_initialize(ctx)
    }

    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        crate::instructions::increment::handle_increment(ctx)
    }
}

#[Account]
pub struct PollAccount {
    #[max_len(32)]
    pub poll_name: String,
}
