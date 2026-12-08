use anchor_lang::prelude::*;

declare_id!("Aura111111111111111111111111111111111111111");

#[program]
pub mod aura_solana {
    use super::*;

    pub fn sistemi_baslat(ctx: Context<SistemiBaslat>) -> Result<()> {
        let kasa = &mut ctx.accounts.ana_kasa;
        kasa.kurucu = ctx.accounts.kurucu.key();
        kasa.baslangic_zamani = Clock::get()?.unix_timestamp;
        kasa.toplam_arz = 2_730_012_400; // 27.300.124,00 $AURA
        kasa.airdrop_havuzu = 1_433_256_510; // %52.5 Halk Airdrop
        kasa.otonom_kasa = 996_454_526;      // %36.5 Otonom Kasa (15 Yil)
        kasa.kurucu_kilitli = 225_226_023;   // 12 Ay Kilitli Kurucu Payi
        kasa.taban_fiyat_dolar = 10;         // Degistirilemez 10 Dolar Kalkani
        msg!("Aura Network ($AURA) Anayasasi Solana uzerinde muhurlendi!");
        Ok(())
    }

    pub fn satis_kontrol(ctx: Context<SatisKontrol>, miktar: u64, guncel_fiyat: u64) -> Result<()> {
        let kasa = &ctx.accounts.ana_kasa;
        if guncel_fiyat < kasa.taban_fiyat_dolar {
            let ceza = (miktar * 90) / 100;
            let net_satis = miktar - ceza;
            msg!("ALARM! Fiyat 10$ altinda. %90 Ceza: {}, Net Satis: {}", ceza, net_satis);
        } else {
            msg!("Guvenli Satis (>= 10$): {} $AURA | Aura Komisyonu: %0", miktar);
        }
        Ok(())
    }
}

#[derive(Accounts)]
pub struct SistemiBaslat<'info> {
    #[account(init, payer = kurucu, space = 8 + 32 + 8 + 8 + 8 + 8 + 8 + 8)]
    pub ana_kasa: Account<'info, AuraAnaKasa>,
    #[account(mut)]
    pub kurucu: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SatisKontrol<'info> {
    pub ana_kasa: Account<'info, AuraAnaKasa>,
}

#[account]
pub struct AuraAnaKasa {
    pub kurucu: Pubkey,
    pub baslangic_zamani: i64,
    pub toplam_arz: u64,
    pub airdrop_havuzu: u64,
    pub otonom_kasa: u64,
    pub kurucu_kilitli: u64,
    pub taban_fiyat_dolar: u64,
}
