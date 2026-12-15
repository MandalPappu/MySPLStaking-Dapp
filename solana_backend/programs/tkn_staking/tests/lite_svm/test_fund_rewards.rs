use {
    crate::helpers::{
        accounts::{
            derive_pool_pda, derive_token_authority_pda, get_pool_state
        },
        instructions::{
            fund_rewards_instruction, initialize_pool_instruction, initialize_vaults_instruction
        },
        setup::{send_transaction, setup_svm},
        token::{
            create_mint, create_token_account, get_token_balance, mint_tokens
        },
    },
    solana_keypair::Keypair,
    solana_signer::Signer,
};

// TEST 1: Successfully fund reward vault.
#[test]
fn test_fund_rewards_success() {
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

    // Mint 10,000 reward tokens.
    mint_tokens(
        &mut svm,
        &payer,
        &reward_mint.pubkey(),
        &authority_reward_account.pubkey(),
        10_000,
        &payer
    );

    // Fund 5,000 reward tokens.
    let amount = 5_000;

    let fund_ix = fund_rewards_instruction(
        payer.pubkey(),
        pool,
        authority_reward_account.pubkey(),
        reward_vault.pubkey(),
        amount,
    );

    send_transaction(
        &mut svm,
        &payer,
        &[fund_ix],
        &[&payer],
    );

    // Verify balances.
    assert_eq!(
        get_token_balance(&mut svm, &authority_reward_account.pubkey()),
        5_000
    );

    assert_eq!(
        get_token_balance(&mut svm, &reward_vault.pubkey()),
        5_000
    );

    // Verify pool state.
    let pool_state = get_pool_state(&mut svm, &pool);

    assert_eq!(pool_state.reward_budget_remaining, 5_000);
}

// TEST 2: Funding more tokens than available should fail.
#[test]
fn test_fund_rewards_insufficient_balance() {
    let (mut svm, payer) = setup_svm();

    let staking_mint = Keypair::new();
    let reward_mint = Keypair::new();

    create_mint(&mut svm, &payer, &staking_mint, 9);
    create_mint(&mut svm, &payer, &reward_mint, 9);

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

    // Create authority reward account.
    let authority_reward_account = Keypair::new();

    create_token_account(
        &mut svm,
        &authority_reward_account,
        &reward_mint.pubkey(),
        &payer,
        &payer.pubkey(),
    );

    // Mint only 500 tokens.
    mint_tokens(
        &mut svm,
        &payer,
        &reward_mint.pubkey(),
        &authority_reward_account.pubkey(),
        500,
        &payer
    );

    // Attempt to fund 1,000 tokens.
    let fund_ix = fund_rewards_instruction(
        payer.pubkey(),
        pool,
        authority_reward_account.pubkey(),
        reward_vault.pubkey(),
        1_000,
    );

    // Use a fresh blockhash for the expected failure.
    svm.expire_blockhash();

    let message = solana_message::Message::new_with_blockhash(
        &[fund_ix],
        Some(&payer.pubkey()),
        &svm.latest_blockhash(),
    );

    let tx = solana_transaction::versioned::VersionedTransaction::try_new(
        solana_message::VersionedMessage::Legacy(message),
        &[&payer],
    )
    .unwrap();

    let result = svm.send_transaction(tx);

    assert!(result.is_err());

    // Verify balances remain unchanged.
    assert_eq!(
        get_token_balance(&mut svm, &authority_reward_account.pubkey()),
        500
    );

    assert_eq!(
        get_token_balance(&mut svm, &reward_vault.pubkey()),
        0
    );

    let pool_state = get_pool_state(&mut svm, &pool);

    assert_eq!(pool_state.reward_budget_remaining, 0);
}