use solana_program::{
    account_info::{next_account_info, AccountInfo},
    clock::Clock,
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
    rent::Rent,
    system_instruction,
    sysvar::Sysvar,
};
use spl_token_2022::{
    extension::transfer_fee::instruction::set_transfer_fee,
    instruction::transfer_checked,
};

solana_program::declare_id!("6h4uwV5FkN3gTVnm3pKVfAmH4FCbCPLjMpB4FAepY3Q3");

pub const OFFICIAL_MINT: Pubkey = solana_program::pubkey!("7ZX3FAud62SKab6UB5DaEy6444enLB6A2WN32FXVd9gP");
pub const OFFICIAL_POOL: Pubkey = solana_program::pubkey!("1JADXvp5mHw3URhWZEvLqWfSU1stBKK9xLWZ1NXbgtZ");
pub const AIRDROP_TRANCHE: u64 = 1_500; // 15.00 $AURA per tranche (20% x 5 = 75.00 $AURA)
pub const MAX_TRANCHES: u8 = 5; // Day 1 + 4 monthly unlocks
pub const MONTHLY_AUTONOMOUS: u64 = 5_535_858; // 55,358.58 $AURA
pub const ANTI_DUMP_FEE_BPS: u16 = 9_000; // 90%
pub const MONTH_SECONDS: i64 = 2_592_000; // 30 days

entrypoint!(process_instruction);

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let (&tag, rest) = instruction_data.split_first().ok_or(ProgramError::InvalidInstructionData)?;
    match tag {
        0 => process_init(program_id, accounts),
        1 => process_sync_shield(program_id, accounts, rest),
        2 => process_claim_airdrop(program_id, accounts),
        3 => process_autonomous_release(program_id, accounts),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

fn process_init(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let iter = &mut accounts.iter();
    let payer = next_account_info(iter)?;
    let state_acc = next_account_info(iter)?;
    let system_prog = next_account_info(iter)?;

    if !payer.is_signer { return Err(ProgramError::MissingRequiredSignature); }
    let (pda, bump) = Pubkey::find_program_address(&[b"aura_state"], program_id);
    if pda != *state_acc.key || !state_acc.data_is_empty() { return Err(ProgramError::AccountAlreadyInitialized); }

    let space = 16;
    let lamports = Rent::get()?.minimum_balance(space);
    invoke_signed(
        &system_instruction::create_account(payer.key, state_acc.key, lamports, space as u64, program_id),
        &[payer.clone(), state_acc.clone(), system_prog.clone()],
        &[&[b"aura_state", &[bump]]],
    )?;

    let clock = Clock::get()?;
    let mut data = state_acc.try_borrow_mut_data()?;
    data[0] = 1;
    data[1] = 0;
    data[2..10].copy_from_slice(&clock.unix_timestamp.to_le_bytes());
    data[10] = bump;
    msg!("Aura Guardian PDA initialized");
    Ok(())
}

fn process_sync_shield(program_id: &Pubkey, accounts: &[AccountInfo], rest: &[u8]) -> ProgramResult {
    if rest.len() < 8 { return Err(ProgramError::InvalidInstructionData); }
    let sol_price_cents = u64::from_le_bytes(rest[..8].try_into().unwrap());

    let iter = &mut accounts.iter();
    let state_acc = next_account_info(iter)?;
    let mint_acc = next_account_info(iter)?;
    let pool_acc = next_account_info(iter)?;
    let pool_aura_vault = next_account_info(iter)?;
    let pool_sol_vault = next_account_info(iter)?;
    let token_prog = next_account_info(iter)?;

    if *mint_acc.key != OFFICIAL_MINT || *pool_acc.key != OFFICIAL_POOL {
        return Err(ProgramError::InvalidAccountData);
    }
    let (pda, bump) = Pubkey::find_program_address(&[b"aura_state"], program_id);
    if pda != *state_acc.key { return Err(ProgramError::InvalidSeeds); }

    let aura_data = pool_aura_vault.try_borrow_data()?;
    let sol_data = pool_sol_vault.try_borrow_data()?;
    if aura_data.len() < 72 || sol_data.len() < 72 { return Err(ProgramError::InvalidAccountData); }

    let aura_reserve = u64::from_le_bytes(aura_data[64..72].try_into().unwrap()) as u128;
    let sol_reserve = u64::from_le_bytes(sol_data[64..72].try_into().unwrap()) as u128;
    if aura_reserve == 0 { return Err(ProgramError::InvalidAccountData); }

    let aura_price_cents = (sol_reserve * (sol_price_cents as u128) * 100) / (aura_reserve * 1_000_000_000);

    let mut data = state_acc.try_borrow_mut_data()?;
    let target_bps = if aura_price_cents < 1_000 { ANTI_DUMP_FEE_BPS } else { 0 };
    let want_active = if target_bps > 0 { 1 } else { 0 };

    if data[1] != want_active {
        let ix = set_transfer_fee(token_prog.key, mint_acc.key, state_acc.key, &[], target_bps, u64::MAX)?;
        invoke_signed(&ix, &[mint_acc.clone(), state_acc.clone()], &[&[b"aura_state", &[bump]]])?;
        data[1] = want_active;
        msg!("On-chain Raydium verified shield updated: {} bps", target_bps);
    }
    Ok(())
}

fn process_claim_airdrop(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let iter = &mut accounts.iter();
    let user = next_account_info(iter)?;
    let receipt_acc = next_account_info(iter)?;
    let state_acc = next_account_info(iter)?;
    let vault_acc = next_account_info(iter)?;
    let user_ata = next_account_info(iter)?;
    let mint_acc = next_account_info(iter)?;
    let token_prog = next_account_info(iter)?;
    let system_prog = next_account_info(iter)?;

    if !user.is_signer { return Err(ProgramError::MissingRequiredSignature); }
    if *mint_acc.key != OFFICIAL_MINT { return Err(ProgramError::InvalidAccountData); }

    let (receipt_pda, r_bump) = Pubkey::find_program_address(&[b"claim", user.key.as_ref()], program_id);
    if receipt_pda != *receipt_acc.key { return Err(ProgramError::InvalidSeeds); }

    let clock = Clock::get()?;
    let space = 16; //: tranches_claimed (1..5), [1..9]: last_claim_ts

    if receipt_acc.data_is_empty() {
        let lamports = Rent::get()?.minimum_balance(space);
        invoke_signed(
            &system_instruction::create_account(user.key, receipt_acc.key, lamports, space as u64, program_id),
            &[user.clone(), receipt_acc.clone(), system_prog.clone()],
            &[&[b"claim", user.key.as_ref(), &[r_bump]]],
        )?;
        let mut r_data = receipt_acc.try_borrow_mut_data()?;
        r_data[0] = 1;
        r_data[1..9].copy_from_slice(&clock.unix_timestamp.to_le_bytes());
    } else {
        let mut r_data = receipt_acc.try_borrow_mut_data()?;
        let claimed_count = r_data[0];
        if claimed_count >= MAX_TRANCHES {
            return Err(ProgramError::Custom(201)); // All 5 tranches (75 $AURA) already claimed
        }
        let last_ts = i64::from_le_bytes(r_data[1..9].try_into().unwrap());
        if clock.unix_timestamp < last_ts + MONTH_SECONDS {
            return Err(ProgramError::Custom(202)); // Next 15 $AURA tranche unlocks after 30 days
        }
        r_data[0] = claimed_count + 1;
        r_data[1..9].copy_from_slice(&clock.unix_timestamp.to_le_bytes());
    }

    let (state_pda, s_bump) = Pubkey::find_program_address(&[b"aura_state"], program_id);
    if state_pda != *state_acc.key { return Err(ProgramError::InvalidSeeds); }

    let ix = transfer_checked(token_prog.key, vault_acc.key, mint_acc.key, user_ata.key, state_acc.key, &[], AIRDROP_TRANCHE, 2)?;
    invoke_signed(
        &ix,
        &[vault_acc.clone(), mint_acc.clone(), user_ata.clone(), state_acc.clone()],
        &[&[b"aura_state", &[s_bump]]],
    )?;
    msg!("15.00 $AURA hybrid airdrop tranche claimed");
    Ok(())
}

fn process_autonomous_release(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let iter = &mut accounts.iter();
    let state_acc = next_account_info(iter)?;
    let auto_vault = next_account_info(iter)?;
    let dest_vault = next_account_info(iter)?;
    let mint_acc = next_account_info(iter)?;
    let token_prog = next_account_info(iter)?;

    let (state_pda, bump) = Pubkey::find_program_address(&[b"aura_state"], program_id);
    if state_pda != *state_acc.key { return Err(ProgramError::InvalidSeeds); }

    let clock = Clock::get()?;
    let mut data = state_acc.try_borrow_mut_data()?;
    let last_ts = i64::from_le_bytes(data[2..10].try_into().unwrap());
    if clock.unix_timestamp < last_ts + MONTH_SECONDS {
        return Err(ProgramError::Custom(100));
    }

    let ix = transfer_checked(token_prog.key, auto_vault.key, mint_acc.key, dest_vault.key, state_acc.key, &[], MONTHLY_AUTONOMOUS, 2)?;
    invoke_signed(
        &ix,
        &[auto_vault.clone(), mint_acc.clone(), dest_vault.clone(), state_acc.clone()],
        &[&[b"aura_state", &[bump]]],
    )?;
    data[2..10].copy_from_slice(&clock.unix_timestamp.to_le_bytes());
    msg!("Monthly 55,358.58 $AURA autonomous release executed");
    Ok(())
}
