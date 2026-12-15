use anchor_lang::prelude::*;

use anchor_spl::token::{
    self,
    Token,
    TokenAccount,
    Transfer,
};

use crate::constants::POOL_SEED;

use crate::error::StakingError;

use crate::rewards::{
    update_pool_reward,
    update_user_reward,
};

use crate::states::{
    StakingPool,
    UserStake,
};

#[derive(Accounts)]
pub struct ClaimReward<'info> {

    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [
            POOL_SEED,
            pool.staking_mint.as_ref()
        ],
        bump = pool.bump,
        constraint = pool.reward_vault == reward_vault.key()
            @ StakingError::InvalidPool
    )]
    pub pool: Account<'info, StakingPool>,

    #[account(
        mut,
        seeds = [
            b"user_stake",
            pool.key().as_ref(),
            user.key().as_ref()
        ],
        bump = user_stake.bump,
        constraint = user_stake.owner == user.key()
            @ StakingError::Unauthorized
    )]
    pub user_stake: Account<'info, UserStake>,

    #[account(
        mut,
        constraint = user_reward_account.owner == user.key()
            @ StakingError::Unauthorized,
        constraint = user_reward_account.mint == pool.reward_mint
            @ StakingError::InvalidMint
    )]
    pub user_reward_account: Account<'info, TokenAccount>,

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
    ctx: Context<ClaimReward>,
) -> Result<()> {

    // STEP 1: Get current timestamp.
    let clock = Clock::get()?;

    // STEP 2: Update global reward accounting.
    update_pool_reward(
        &mut ctx.accounts.pool,
        clock.unix_timestamp,
    )?;

    // STEP 3: Update user's pending rewards.
    update_user_reward(
        &mut ctx.accounts.user_stake,
        ctx.accounts.pool.reward_per_token_stored,
    )?;

    // STEP 4: Read pending rewards.
    let reward_amount =
        ctx.accounts.user_stake.pending_rewards;

    require!(
        reward_amount > 0,
        StakingError::NoRewardsAvailable
    );

    // STEP 5: Validate reward vault balance.
    require!(
        ctx.accounts.reward_vault.amount >= reward_amount,
        StakingError::InsufficientRewards
    );

    // STEP 6: Prepare PDA signer seeds.
    let staking_mint = ctx.accounts.pool.staking_mint;

    let bump = [ctx.accounts.pool.bump];

    let seeds: &[&[u8]] = &[
        POOL_SEED,
        staking_mint.as_ref(),
        &bump,
    ];

    let signer_seeds = &[seeds];

    // STEP 7: Prepare token transfer.
    let cpi_accounts = Transfer {
        from: ctx.accounts.reward_vault.to_account_info(),
        to: ctx.accounts.user_reward_account.to_account_info(),
        authority: ctx.accounts.pool.to_account_info(),
    };

    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.token_program.key(),
        cpi_accounts,
        signer_seeds,
    );

    // STEP 8: Transfer reward tokens.
    token::transfer(
        cpi_context,
        reward_amount,
    )?;

    // STEP 9: Reset pending rewards.
    ctx.accounts.user_stake.pending_rewards = 0;

    msg!("Rewards claimed successfully!");

    msg!("Reward amount: {}", reward_amount);

    Ok(())
}