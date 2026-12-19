use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program::invoke,
    program_error::ProgramError,
    pubkey::Pubkey,
    system_instruction,
};

entrypoint!(process_instruction);

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let iter = &mut accounts.iter();
    let trader = next_account_info(iter)?;
    let pool_pda = next_account_info(iter)?;
    let creator = next_account_info(iter)?;
    let admin = next_account_info(iter)?;
    let system_program = next_account_info(iter)?;

    if !trader.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let mode = instruction_data.first().copied().unwrap_or(1);
    let amount = if instruction_data.len() >= 9 {
        u64::from_le_bytes(instruction_data[1..9].try_into().unwrap())
    } else {
        0
    };

    if mode == 1 && amount > 0 {
        let c_fee = amount * 3 / 1000;
        let a_fee = amount * 7 / 1000;
        let pool_amt = amount - c_fee - a_fee;

        invoke(&system_instruction::transfer(trader.key, creator.key, c_fee), &[trader.clone(), creator.clone(), system_program.clone()])?;
        invoke(&system_instruction::transfer(trader.key, admin.key, a_fee), &[trader.clone(), admin.clone(), system_program.clone()])?;
        invoke(&system_instruction::transfer(trader.key, pool_pda.key, pool_amt), &[trader.clone(), pool_pda.clone(), system_program.clone()])?;
        msg!("TerritoryX Buy Locked: {}", pool_amt);
    } else if mode == 2 && amount > 0 && pool_pda.owner == program_id {
        let c_fee = amount * 3 / 1000;
        let a_fee = amount * 7 / 1000;
        let user_amt = amount - c_fee - a_fee;

        **pool_pda.try_borrow_mut_lamports()? -= amount;
        **creator.try_borrow_mut_lamports()? += c_fee;
        **admin.try_borrow_mut_lamports()? += a_fee;
        **trader.try_borrow_mut_lamports()? += user_amt;
        msg!("TerritoryX Sell Paid: {}", user_amt);
    } else if mode == 3 && pool_pda.owner == program_id {
        let ten_pct = pool_pda.lamports() / 10;
        if ten_pct > 0 {
            **pool_pda.try_borrow_mut_lamports()? -= ten_pct;
            **creator.try_borrow_mut_lamports()? += ten_pct;
            msg!("12H War 10% Transferred: {}", ten_pct);
        }
    }

    Ok(())
}
