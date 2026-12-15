use {
    crate::helpers::{
        accounts::{
            derive_pool_pda, derive_token_authority_pda, derive_user_stake_pda, get_pool_state, get_user_stake_state
        },
        instructions::{
            initialize_pool_instruction, initialize_user_stake_instruction, initialize_vaults_instruction, stake_instruction
        },
        setup::{send_transaction, setup_svm},
        token::{
            create_mint, create_token_account, get_token_balance, mint_tokens
        },
    },
    solana_keypair::Keypair,
    solana_signer::Signer,
};

// TEST 1: Successfully stake tokens.
#[test]
fn test_stake_success() {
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

    // Create user's staking token account.
    let user_token_account = Keypair::new();

    create_token_account(
        &mut svm,
        &user_token_account,
        &staking_mint.pubkey(),
        &payer,
        &payer.pubkey(),
    );

    // Mint 1,000 tokens to user.
    mint_tokens(
        &mut svm,
        &payer,
        &staking_mint.pubkey(),
        &user_token_account.pubkey(),
        1_000,
        &payer,
    );

    assert_eq!(
        get_token_balance(&mut svm, &user_token_account.pubkey()),
        1_000
    );

    // Stake 500 tokens.
    let amount = 500;

    let stake_ix = stake_instruction(
        payer.pubkey(),
        pool,
        user_stake,
        user_token_account.pubkey(),
        staking_vault.pubkey(),
        amount,
    );

    send_transaction(
        &mut svm,
        &payer,
        &[stake_ix],
        &[&payer],
    );

    // Verify user stake state.
    let user_state =
        get_user_stake_state(&mut svm, &user_stake);

    assert_eq!(user_state.owner, payer.pubkey());
    assert_eq!(user_state.amount, amount);

    // Verify pool state.
    let pool_state = get_pool_state(&mut svm, &pool);

    assert_eq!(pool_state.total_staked, amount);

    // Verify token balances.
    assert_eq!(
        get_token_balance(&mut svm, &user_token_account.pubkey()),
        500
    );

    assert_eq!(
        get_token_balance(&mut svm, &staking_vault.pubkey()),
        500
    );
}