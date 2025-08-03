use anchor_lang::prelude::*;

declare_id!("5uA9TNstuYwimmbbf5b61raskBsut7937teJoyfCqJGg");

#[program]
pub mod solana_favorites_contract {
    use anchor_lang::context;

    use super::*;

    pub fn initialize(context:Context<Initialize> ,number: u32, color: String, hobbies: Vec<String>) -> Result<()>{
        
        context.accounts.data_account.number = number;
        context.accounts.data_account.color = color;
        context.accounts.data_account.hobbies = hobbies;
        
        msg!("Your favorate color:{color}, number:{number},hobbies:{hobbies}");
        Ok(()) 
    }

    pub fn print(context:Context<Print>) -> Result<()>{
        msg!("printed");
        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct Favorites{
    number : u32,
    #[max_len(50)]
    color: String,
    #[max_len(15,5)]
    hobbies: Vec<String>
}

#[derive(Accounts)]
pub struct Initialize<'info>{
    #[account(mut)]
    user: Signer<'info>,

    #[account(
        init,
        payer = user,
        space = 8 + Favorites::INIT_SPACE,
        seeds = [b"favourites",user.key().as_ref()],
        bump
    )]
    data_account: Account<'info,Favorites>,
    system_program: Program<'info,System>
}

#[derive(Accounts)]
pub struct Print<'info>{
    #[account(mut)]
    user: Signer<'info>,

    #[account(mut)]
    data_account: Account<'info,Favorites>
}