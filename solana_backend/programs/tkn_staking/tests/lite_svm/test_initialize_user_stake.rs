use {
    crate::helpers::{                //test pass
        accounts::{
            derive_pool_pda, derive_token_authority_pda, derive_user_stake_pda, get_pool_state, get_user_stake_state
        },
        instructions::{
            initialize_pool_instruction, initialize_user_stake_instruction, initialize_vaults_instruction
        },
        setup::{send_transaction, setup_svm},
        token::create_mint,
    },
    solana_keypair::Keypair,
    solana_signer::Signer,
};

// TEST 1: Successfully initialize user stake account.
#[test]
fn test_initialize_user_stake_success() {
    let (mut svm, payer) = setup_svm();

    // Create token mints.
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

    // Derive user stake PDA.
    let (user_stake, user_stake_bump) =
        derive_user_stake_pda(&pool, &payer.pubkey());

    // Build initialize user stake instruction.
    let initialize_user_stake_ix =
        initialize_user_stake_instruction(
            payer.pubkey(),
            pool,
            user_stake,
        );

    // Execute instruction.
    send_transaction(
        &mut svm,
        &payer,
        &[initialize_user_stake_ix],
        &[&payer],
    );

    // Fetch user stake account.
    let user_stake_state =
        get_user_stake_state(&svm, &user_stake);

    // Verify state.
    assert_eq!(user_stake_state.owner, payer.pubkey());
    assert_eq!(user_stake_state.amount, 0);
    assert_eq!(user_stake_state.pending_rewards, 0);
    assert_eq!(user_stake_state.reward_per_token_paid, 0);
    assert_eq!(user_stake_state.bump, user_stake_bump);

    // Verify pool is unchanged.
    let pool_state = get_pool_state(&mut svm, &pool);

    assert_eq!(pool_state.total_staked, 0);
}

// TEST 2: Same user cannot initialize the same PDA twice.
#[test]
fn test_initialize_user_stake_twice_should_fail() {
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

    // Derive user stake PDA.
    let (user_stake, _) =
        derive_user_stake_pda(&pool, &payer.pubkey());

    // First initialization.
    let first_ix = initialize_user_stake_instruction(
        payer.pubkey(),
        pool,
        user_stake,
    );

    send_transaction(
        &mut svm,
        &payer,
        &[first_ix],
        &[&payer],
    );

    // Second initialization using the same PDA.
    let second_ix = initialize_user_stake_instruction(
        payer.pubkey(),
        pool,
        user_stake,
    );

    let result = {
        use solana_message::{Message, VersionedMessage};
        use solana_transaction::versioned::VersionedTransaction;

        let message = Message::new_with_blockhash(
            &[second_ix],
            Some(&payer.pubkey()),
            &svm.latest_blockhash(),
        );

        let tx = VersionedTransaction::try_new(
            VersionedMessage::Legacy(message),
            &[&payer],
        )
        .unwrap();

        svm.send_transaction(tx)
    };

    assert!(result.is_err());

    // Verify original account still exists and is unchanged.
    let state = get_user_stake_state(&svm, &user_stake);

    assert_eq!(state.owner, payer.pubkey());
    assert_eq!(state.amount, 0);
}