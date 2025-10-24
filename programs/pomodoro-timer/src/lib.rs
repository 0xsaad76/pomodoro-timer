use anchor_lang::prelude::*;

declare_id!("6F6mS7ZdaJddiamBmi63MrJKk9JKCjUZP68RKDq1zztE");

#[program]
pub mod pomodoro_timer {
    use super::*;

     // initializing accont
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let stats = &mut ctx.accounts.pomodoro_stats;
        stats.total_sessions = 0;
        stats.authority = *ctx.accounts.authority.key;
        Ok(())
    }

    // call when user completes a pomodoro session.
    pub fn complete_session(ctx: Context<UpdateStats>) -> Result<()> {
        let stats = &mut ctx.accounts.pomodoro_stats;
        stats.total_sessions += 1;
        msg!("🎯 Session completed! Total sessions: {}", stats.total_sessions);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = authority, space = 8 + 8 + 32)]
    pub pomodoro_stats: Account<'info, PomodoroStats>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateStats<'info> {
    #[account(mut, has_one = authority)]
    pub pomodoro_stats: Account<'info, PomodoroStats>,
    pub authority: Signer<'info>,
}

#[account]
pub struct PomodoroStats {
    pub total_sessions: u64,
    pub authority: Pubkey,
}
