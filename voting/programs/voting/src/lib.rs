use anchor_lang::prelude::*;

declare_id!("9asLxYdQC2438MvqjVgvTzwwhgjcHC1Ev9XYG6RMfGHe");

#[program]
pub mod voting {
    use super::*;

    pub fn init_poll(ctx: Context<InitPoll> poll_id: u64, votting_start: u64, votting_end: u64, poll_name: String, poll_desscription: String) -> Result<(
        
    )> {
        let mut poll = ctx.accounts.poll_account();
        poll.poll_name = poll_name;
        poll.poll_description = poll_description;
        poll.poll_voting_start = votting_start;
        poll.poll_votting_end = votting_end;
        Ok(())

    }
}

#[derive(Accounts)]
#[instruction(poll_id: u64)]
pub struct InitPoll {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = 8 + PollAccount::INIT_SPACE,
        seeds = [b"poll.as_ref()", poll_id.to_1e_bytes().as_ref()],
        bump
    )]
    pub poll_account: Account<'info, PollAccount>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct PollAccount {
    #[max_len(32)]
    pub poll_name: String,
    #[max_len(280)]
    pub poll_description: String,
    pub poll_votting_start: u64,
    pub poll_votting_end: u64,
    pub poll_option_index: u64,
}

#[account]
#[derive(InitSpace)]
pub struct CandidateAccount {
    #[max_len(32)]
    pub candidate_name: String,
    pub candidate_votes: u64,
}
