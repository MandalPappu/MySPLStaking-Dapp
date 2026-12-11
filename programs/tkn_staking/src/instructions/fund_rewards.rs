use anchor_lang::prelude::*;
use anchor_spl::token::{
    self,
    Token,
    TokenAccount,
    Transfer,
};

use crate::constants::POOL_SEED;
use crate::error::StakingError;
use crate::rewards::update_pool_reward;
use crate::states::StakingPool;

#[derive(Accounts)]
pub struct FundRewards<'info> {

    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [
            POOL_SEED,
            pool.staking_mint.as_ref()
        ],
        bump = pool.bump,
        has_one = authority,
        constraint = pool.reward_vault != Pubkey::default()
            @ StakingError::InvalidPool
    )]
    pub pool: Account<'info, StakingPool>,

    #[account(
        mut,
        constraint = authority_reward_account.owner == authority.key()
            @ StakingError::Unauthorized,
        constraint = authority_reward_account.mint == pool.reward_mint
            @ StakingError::InvalidMint
    )]
    pub authority_reward_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        address = pool.reward_vault,
        constraint = reward_vault.mint == pool.reward_mint
            @ StakingError::InvalidMint,
        constraint = reward_vault.owner == pool.key()
            @ StakingError::InvalidPool
    )]
    pub reward_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub(crate) fn handler(
    ctx: Context<FundRewards>,
    amount: u64,
) -> Result<()> {

    require!(
        amount > 0,
        StakingError::InvalidAmount
    );

    let current_time = Clock::get()?.unix_timestamp;

    // Settle rewards using the OLD budget first.
    update_pool_reward(
        &mut ctx.accounts.pool,
        current_time,
    )?;

    // Calculate the new budget safely.
    let new_budget = ctx.accounts.pool
        .reward_budget_remaining
        .checked_add(amount)
        .ok_or(StakingError::ArithmeticOverflow)?;

    // Transfer reward tokens into the vault.
    let cpi_accounts = Transfer {
        from: ctx.accounts.authority_reward_account.to_account_info(),
        to: ctx.accounts.reward_vault.to_account_info(),
        authority: ctx.accounts.authority.to_account_info(),
    };

    let cpi_context = CpiContext::new(
        ctx.accounts.token_program.key(),
        cpi_accounts,
    );

    token::transfer(cpi_context, amount)?;

    // Update remaining reward budget.
    ctx.accounts.pool.reward_budget_remaining = new_budget;

    msg!("Rewards funded successfully!");
    msg!("Amount deposited: {}", amount);
    msg!("Remaining reward budget: {}", new_budget);

    Ok(())
}