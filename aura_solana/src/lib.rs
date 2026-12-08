use anchor_lang::prelude::*;

declare_id!("Aura111111111111111111111111111111111111111");

const OTUZ_GUN_SANIYE: i64 = 2_592_000; // 30 gun (1 ay)

#[program]
pub mod aura_solana {
    use super::*;

    pub fn sistemi_baslat(ctx: Context<SistemiBaslat>) -> Result<()> {
        let kasa = &mut ctx.accounts.ana_kasa;
        let simdi = Clock::get()?.unix_timestamp;
        kasa.kurucu = ctx.accounts.kurucu.key();
        kasa.baslangic_zamani = simdi;
        kasa.son_kurucu_acilis = simdi;
        kasa.son_otonom_acilis = simdi;
        kasa.kurucu_acilan_ay = 0;
        kasa.otonom_acilan_ay = 0;
        kasa.toplam_arz = 2_730_012_400;     // 27.300.124,00 $AURA
        kasa.airdrop_havuzu = 1_433_256_510; // %52.5 Halk Airdrop
        kasa.otonom_kasa = 996_454_526;      // %36.5 Otonom Kasa (15 Yil)
        kasa.kurucu_kilitli = 225_226_023;   // 12 Ay Kilitli Kurucu Payi
        kasa.taban_fiyat_dolar = 10;         // Degistirilemez 10 Dolar Kalkani
        msg!("Aura Network ($AURA) Anayasasi Solana uzerinde muhurlendi!");
        Ok(())
    }

    // 12 AYLIK KURUCU KILIT ACILIMI (HER 30 GUNDE BIR 187.688,35 $AURA)
    pub fn kurucu_payi_ac(ctx: Context<KilitIslem>) -> Result<()> {
        let kasa = &mut ctx.accounts.ana_kasa;
        let simdi = Clock::get()?.unix_timestamp;
        require!(kasa.kurucu_acilan_ay < 12, AuraHata::KilitTamamlandi);
        require!(simdi >= kasa.son_kurucu_acilis + OTUZ_GUN_SANIYE, AuraHata::VadeDolmadi);

        let aylik_miktar: u64 = 18_768_835; // 187.688,35 $AURA
        kasa.kurucu_kilitli -= aylik_miktar;
        kasa.kurucu_acilan_ay += 1;
        kasa.son_kurucu_acilis = simdi;
        msg!("{}. Ay Kurucu Payi Acildi: 187.688,35 $AURA", kasa.kurucu_acilan_ay);
        Ok(())
    }
    // 15 YILLIK (180 AY) OTONOM KASA DAGITIMI (AYLIK 55.358,58 $AURA)
    pub fn otonom_kasa_dagit(ctx: Context<KilitIslem>) -> Result<()> {
        let kasa = &mut ctx.accounts.ana_kasa;
        let simdi = Clock::get()?.unix_timestamp;
        require!(kasa.otonom_acilan_ay < 180, AuraHata::KilitTamamlandi);
        require!(simdi >= kasa.son_otonom_acilis + OTUZ_GUN_SANIYE, AuraHata::VadeDolmadi);

        let aylik_otonom: u64 = 5_535_858; // 55.358,58 $AURA
        let likidite = (aylik_otonom * 40) / 100;
        let gelistirici = (aylik_otonom * 30) / 100;
        let yeni_airdrop = (aylik_otonom * 20) / 100;
        let guvenlik = aylik_otonom - (likidite + gelistirici + yeni_airdrop);

        kasa.otonom_kasa -= aylik_otonom;
        kasa.otonom_acilan_ay += 1;
        kasa.son_otonom_acilis = simdi;
        msg!("{}. Ay Otonom Dagitildi -> Likidite: {}, Gelistirici: {}, Airdrop: {}, Guvenlik: {}",
            kasa.otonom_acilan_ay, likidite, gelistirici, yeni_airdrop, guvenlik);
        Ok(())
    }

    // 10 DOLAR KORUMA KALKANI (%50 LIKIDITE, %30 SADAKAT, %20 KURUCU)
    pub fn satis_kontrol(ctx: Context<KilitIslem>, miktar: u64, guncel_fiyat: u64) -> Result<()> {
        let kasa = &ctx.accounts.ana_kasa;
        if guncel_fiyat < kasa.taban_fiyat_dolar {
            let ceza = (miktar * 90) / 100;
            let likidite_payi = (ceza * 50) / 100;
            let sadakat_payi = (ceza * 30) / 100;
            let kurucu_payi = ceza - (likidite_payi + sadakat_payi);
            msg!("ALARM! 10$ Alti Satis. %90 Ceza -> Likidite: {}, Sadakat: {}, Kurucu: {}",
                likidite_payi, sadakat_payi, kurucu_payi);
        } else {
            msg!("Guvenli Satis (>= 10$): {} $AURA | Aura Komisyonu: %0", miktar);
        }
        Ok(())
    }
}

#[derive(Accounts)]
pub struct SistemiBaslat<'info> {
    #[account(init, payer = kurucu, space = 8 + 32 + 8 + 8 + 8 + 4 + 4 + 8 + 8 + 8 + 8 + 8)]
    pub ana_kasa: Account<'info, AuraAnaKasa>,
    #[account(mut)]
    pub kurucu: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct KilitIslem<'info> {
    #[account(mut)]
    pub ana_kasa: Account<'info, AuraAnaKasa>,
}

#[account]
pub struct AuraAnaKasa {
    pub kurucu: Pubkey,
    pub baslangic_zamani: i64,
    pub son_kurucu_acilis: i64,
    pub son_otonom_acilis: i64,
    pub kurucu_acilan_ay: u32,
    pub otonom_acilan_ay: u32,
    pub toplam_arz: u64,
    pub airdrop_havuzu: u64,
    pub otonom_kasa: u64,
    pub kurucu_kilitli: u64,
    pub taban_fiyat_dolar: u64,
}

#[derive(Accounts)]
#[instruction(kimlik_ozeti: [u8; 32])]
pub struct AirdropTalep<'info> {
    #[account(mut)]
    pub ana_kasa: Account<'info, AuraAnaKasa>,
    #[account(
        init,
        payer = kullanici,
        space = 8 + 1 + 32 + 32,
        seeds = [b"airdrop", kimlik_ozeti.as_ref()],
        bump
    )]
    pub kullanici_kaydi: Account<'info, AirdropKaydi>,
    #[account(mut)]
    pub kullanici: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct AirdropKaydi {
    pub alindi_mi: bool,
    pub kullanici: Pubkey,
    pub kimlik_ozeti: [u8; 32],
}

#[error_code]
pub enum AuraHata {
    #[msg("Henuz 30 gunluk kilit suresi dolmadi!")]
    VadeDolmadi,
    #[msg("Bu kasanin tum taksitleri zaten acildi!")]
    KilitTamamlandi,
    #[msg("Bu insanlik kimligi daha once 75 $AURA hakkini kullandi!")]
    ZatenAlindi,
    #[msg("Halk Airdrop havuzu tamamen dagitildi!")]
    HavuzTukendi,
}
