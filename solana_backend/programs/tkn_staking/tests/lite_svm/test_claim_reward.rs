use {
    crate::helpers::{
        accounts::{
            derive_pool_pda, derive_token_authority_pda, derive_user_stake_pda, get_pool_state, get_user_stake_state
        },
        instructions::{
            claim_reward_instruction, fund_rewards_instruction, initialize_pool_instruction, initialize_user_stake_instruction, initialize_vaults_instruction, stake_instruction
        },
        setup::{send_transaction, setup_svm},
        token::{
            create_mint, create_token_account, get_token_balance, mint_tokens
        },
    },
    solana_keypair::Keypair,
    solana_signer::Signer,
};

// TEST 1: Successfully claim staking rewards.
#[test]
fn test_claim_reward_success() {
    let (mut svm, payer) = setup_svm();

    // Create mints.
    let staking_mint = Keypair::new();
    let reward_mint = Keypair::new();

    create_mint(&mut svm, &payer, &staking_mint, 9);
    create_mint(&mut svm, &payer, &reward_mint, 9);

    // Derive pool PDA.
    let (pool, _) = derive_pool_pda(&staking_mint.pubkey());
    let (token_authority_pda, _) = derive_token_authority_pda(&pool);

    // Initialize pool.
    let initialize_pool_ix = initialize_pool_instruction(
        payer.pubkey(),
        staking_mint.pubkey(),
        reward_mint.pubkey(),
        pool,
        token_authority_pda,
        1_000,
    );

    send_transaction(
        &mut svm,
        &payer,
        &[initialize_pool_ix],
        &[&payer],
    );

    // Initialize vaults.
    let staking_vault = Keypair::new();
    let reward_vault = Keypair::new();

    let initialize_vaults_ix = initialize_vaults_instruction(
        payer.pubkey(),
        pool,
        staking_mint.pubkey(),
        reward_mint.pubkey(),
        staking_vault.pubkey(),
        reward_vault.pubkey(),
    );

    send_transaction(
        &mut svm,
        &payer,
        &[initialize_vaults_ix],
        &[&payer, &staking_vault, &reward_vault],
    );

    // Create authority reward token account.
    let authority_reward_account = Keypair::new();

    create_token_account(
        &mut svm,
        &authority_reward_account,
        &reward_mint.pubkey(),
        &payer,
        &payer.pubkey(),
    );

    // Mint reward tokens.
    mint_tokens(
        &mut svm,
        &payer,
        &reward_mint.pubkey(),
        &authority_reward_account.pubkey(),
        100_000,
        &payer
    );

    // Fund reward vault.
    let fund_ix = fund_rewards_instruction(
        payer.pubkey(),
        pool,
        authority_reward_account.pubkey(),
        reward_vault.pubkey(),
        100_000,
    );

    send_transaction(
        &mut svm,
        &payer,
        &[fund_ix],
        &[&payer],
    );

    // Initialize user stake PDA.
    let (user_stake, _) =
        derive_user_stake_pda(&pool, &payer.pubkey());

    let initialize_user_ix =
        initialize_user_stake_instruction(
            payer.pubkey(),
            pool,
            user_stake,
        );

    send_transaction(
        &mut svm,
        &payer,
        &[initialize_user_ix],
        &[&payer],
    );

    // Create user staking token account.
    let user_staking_account = Keypair::new();

    create_token_account(
        &mut svm,
        &user_staking_account,
        &staking_mint.pubkey(),
        &payer,
        &payer.pubkey(),
    );

    // Mint 1,000 staking tokens.
    mint_tokens(
        &mut svm,
        &payer,
        &staking_mint.pubkey(),
        &user_staking_account.pubkey(),
        1_000,
        &payer
    );

    // Stake 1,000 tokens.
    let stake_ix = stake_instruction(
        payer.pubkey(),
        pool,
        user_stake,
        user_staking_account.pubkey(),
        staking_vault.pubkey(),
        1_000,
    );

    send_transaction(
        &mut svm,
        &payer,
        &[stake_ix],
        &[&payer],
    );

    // Create user reward token account.
    let user_reward_account = Keypair::new();

    create_token_account(
        &mut svm,
        &user_reward_account,
        &reward_mint.pubkey(),
        &payer,
        &payer.pubkey(),
    );

    // Advance LiteSVM clock to allow rewards to accrue.
    let current_slot = svm.get_sysvar::<
        anchor_lang::solana_program::clock::Clock
    >().slot;

    svm.warp_to_slot(current_slot + 100);

    // Claim rewards.
    let claim_ix = claim_reward_instruction(
        payer.pubkey(),
        pool,
        user_stake,
        user_reward_account.pubkey(),
        reward_vault.pubkey(),
    );

    send_transaction(
        &mut svm,
        &payer,
        &[claim_ix],
        &[&payer],
    );

    // Verify user received rewards.
    let claimed_amount =
        get_token_balance(&mut svm, &user_reward_account.pubkey());

    assert!(claimed_amount > 0);

    // Verify reward vault decreased.
    assert_eq!(
        get_token_balance(&mut svm, &reward_vault.pubkey()),
        100_000 - claimed_amount
    );

    // Verify user stake state.
    let user_state =
        get_user_stake_state(&mut svm, &user_stake);

    assert_eq!(user_state.amount, 1_000);
    assert_eq!(user_state.pending_rewards, 0);

    // Verify pool state.
    let pool_state = get_pool_state(&mut svm, &pool);

    assert_eq!(
        pool_state.reward_budget_remaining,
        100_000 - claimed_amount
    );
}