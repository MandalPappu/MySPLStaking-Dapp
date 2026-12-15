use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{
            instruction::Instruction,
            system_program,
        },
        InstructionData,
        ToAccountMetas
    },
    anchor_spl::token,
    tkn_staking::{
        accounts, instruction as Inst, ID as PROGRAM_ID
    }
};

// =====================================================
// 1. INITIALIZE POOL INSTRUCTION
// =====================================================


pub fn initialize_pool_instruction(
    authority:Pubkey,
    staking_mint:Pubkey,
    reward_mint:Pubkey,
    pool:Pubkey,
    token_authority:Pubkey,
    reward_rate:u64
) -> Instruction {
    Instruction {
        program_id: PROGRAM_ID, 
        accounts: accounts::InitializePool {
            authority,
            staking_mint,
            reward_mint,
            pool,
            token_authority,
            token_program:token::ID,
            system_program:system_program::ID
        }.to_account_metas(None),
        data: Inst::InitializePool {
            reward_rate
        }
        .data(),
    }
}

// =====================================================
// 2. INITIALIZE VAULTS INSTRUCTION
// =====================================================

pub fn initialize_vaults_instruction(
    authority:Pubkey,
    pool:Pubkey,
    staking_mint:Pubkey,
    reward_mint:Pubkey,
    staking_vault:Pubkey,
    reward_vault:Pubkey
) -> Instruction {
    Instruction { 
        program_id: PROGRAM_ID, 
        accounts: accounts::InitializeVaults {
            authority,
            pool,
            staking_mint,
            reward_mint,
            staking_vault,
            reward_vault,
            token_program:token::ID,
            system_program:system_program::ID
        }.to_account_metas(None), 
        data: Inst::InitializeVaults {}.data(),
    }
}

pub fn initialize_user_stake_instruction(
    user: Pubkey,
    pool: Pubkey,
    user_stake: Pubkey,
) -> Instruction {

    Instruction {
        program_id: PROGRAM_ID,

        accounts: accounts::InitializeUserStake {
            user,
            pool,
            user_stake,
            system_program: system_program::ID,
        }
        .to_account_metas(None),

        data: Inst::InitializeUserStake {}.data(),
    }
}

// =====================================================
// 4. STAKE INSTRUCTION
// =====================================================

pub fn stake_instruction(
    user: Pubkey,
    pool: Pubkey,
    user_stake: Pubkey,
    user_token_account: Pubkey,
    staking_vault: Pubkey,
    amount: u64,
) -> Instruction {

    Instruction {
        program_id: PROGRAM_ID,

        accounts: accounts::Stake {
            user,
            pool,
            user_stake,
            owner: user,
            user_token_account,
            staking_vault,
            token_program: token::ID,
        }
        .to_account_metas(None),

        data:Inst::InitializeStake {
            amount,
        }.data(),
    }
}

//=====================================================
//5. UNSTAKE INSTRUCTION
//=====================================================

pub fn unstake_instruction(
    user: Pubkey,
    pool: Pubkey,
    user_stake: Pubkey,
    user_token_account: Pubkey,
    staking_vault: Pubkey,
    amount: u64,
) -> Instruction {

    Instruction {
        program_id: PROGRAM_ID,

        accounts: accounts::Unstake {
            user,
            pool,
            user_stake,
            user_token_account,
            staking_vault,
            token_program: token::ID,
        }
        .to_account_metas(None),
        data: Inst::InitializeUnstake {
            amount,
        }.data(),
    }
}

// =====================================================
// 6. CLAIM REWARD INSTRUCTION
// =====================================================

pub fn claim_reward_instruction(
    user: Pubkey,
    pool: Pubkey,
    user_stake: Pubkey,
    user_reward_account: Pubkey,
    reward_vault: Pubkey,
) -> Instruction {

    Instruction {
        program_id: PROGRAM_ID,

        accounts: accounts::ClaimReward {
            user,
            pool,
            user_stake,
            user_reward_account,
            reward_vault,
            token_program: token::ID,
        }
        .to_account_metas(None),

        data: Inst::ClaimReward {}.data(),
    }
}

// =====================================================
// 7. FUND REWARDS INSTRUCTION
// =====================================================

pub fn fund_rewards_instruction(
    authority: Pubkey,
    pool: Pubkey,
    authority_reward_account: Pubkey,
    reward_vault: Pubkey,
    amount: u64,
) -> Instruction {

    Instruction {
        program_id: PROGRAM_ID,

        accounts: accounts::FundRewards {
            authority,
            pool,
            authority_reward_account,
            reward_vault,
            token_program: token::ID,
        }
        .to_account_metas(None),

        data: Inst::FundRewards {
            amount,
        }
        .data(),
    }
}