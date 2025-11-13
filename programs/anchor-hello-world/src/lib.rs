use anchor_lang::prelude::*;

declare_id!("ErwuBpaBbeNY7oidN2PuibuSZcZjYeXPjR27FmAkDgso");

#[program]
pub mod anchor_hello_world {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
