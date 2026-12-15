use {
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_signer::Signer,
    solana_message::{Message, VersionedMessage},
    solana_transaction::versioned::VersionedTransaction,
    anchor_lang::solana_program::instruction::Instruction,
    tkn_staking::ID as PROGRAM_ID
};


pub fn setup_svm() -> (LiteSVM, Keypair) {

    let mut svm = LiteSVM::new()
            .with_default_programs();
    let program_bytes = include_bytes!("../../../../../target/deploy/tkn_staking.so");
    svm.add_program(PROGRAM_ID, program_bytes).expect("failed to load tkn_staking program!");

    let payer = Keypair::new();

    svm.airdrop(&payer.pubkey(), 2 * 1_000_000_000).expect("airdrop failed!");

    (svm, payer)
}

pub fn send_transaction(
    svm: &mut LiteSVM,
    payer: &Keypair,
    instructions:&[Instruction],
    signers:&[&Keypair]
) {
    let message = Message::new_with_blockhash(instructions, Some(&payer.pubkey()), &svm.latest_blockhash());

    // Get all required signer public keys.
    let required_signers = &message.account_keys
        [..message.header.num_required_signatures as usize];
    
    // Include payer and remove duplicate or unnecessary signers.
    let mut unique_signers: Vec<&Keypair> = Vec::new();


    for signer in signers.iter().copied().chain(std::iter::once(payer)) {
        let signer_pubkey = signer.pubkey();

        if required_signers.contains(&signer_pubkey)
            && !unique_signers
                .iter()
                .any(|existing| existing.pubkey() == signer_pubkey)
        {
            unique_signers.push(signer);
        }
    }

   let tx = VersionedTransaction::try_new(
        VersionedMessage::Legacy(message),
        &unique_signers,
    )
    .expect("Transaction creation failed!");
    
    svm.send_transaction(tx).expect("transaction excution failed!");
}