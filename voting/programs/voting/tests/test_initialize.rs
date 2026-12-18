use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

#[test]
fn test_init_poll() {
    let program_id = voting::id();
    let payer = Keypair::new();
    let poll_id = 42_u64;
    let poll_account = Pubkey::find_program_address(
        &[b"poll.as_ref()", poll_id.to_le_bytes().as_ref()],
        &program_id,
    )
    .0;

    let mut svm = LiteSVM::new();
    let program_bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/voting.so"
    ));
    svm.add_program(program_id, program_bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

    let instruction = Instruction {
        program_id,
        accounts: voting::accounts::InitPoll {
            signer: payer.pubkey(),
            poll_account,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: voting::instruction::InitPoll {
            poll_id,
            voting_start: 100,
            voting_end: 200,
            poll_name: "Test poll".to_owned(),
            poll_description: "A poll used by the initialization test".to_owned(),
        }
        .data(),
    };

    let blockhash = svm.latest_blockhash();
    let message = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let transaction =
        VersionedTransaction::try_new(VersionedMessage::Legacy(message), &[&payer]).unwrap();

    svm.send_transaction(transaction).unwrap();

    let poll = svm.get_account(&poll_account).unwrap();
    let mut data = poll.data.as_slice();
    let poll_state = voting::PollAccount::try_deserialize(&mut data).unwrap();
    assert_eq!(poll_state.poll_name, "Test poll");
    assert_eq!(
        poll_state.poll_description,
        "A poll used by the initialization test"
    );
    assert_eq!(poll_state.poll_voting_start, 100);
    assert_eq!(poll_state.poll_voting_end, 200);
    assert_eq!(poll_state.poll_option_index, 0);
}
