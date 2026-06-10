use chrono::{Duration, Local, NaiveDate};
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskLevel {
    Safe,
    Elevated,
    High,
    Extreme,
}

#[derive(Debug)]
pub struct WatermelonInput {
    pub purchase_date: NaiveDate,
    pub days_since_purchase: f32,
    pub storage_temp_celsius: f32,
    pub rind_damaged: bool,
    pub active_fermentation_signs: bool,
}

#[derive(Debug)]
pub struct WatermelonPrediction {
    pub days_remaining: f32,
    pub estimated_explosion_date: NaiveDate,
    pub risk_level: RiskLevel,
    pub recommendation: String,
}

impl WatermelonInput {
    pub fn predict_explosion_risk(&self) -> WatermelonPrediction {
        // Se já houver sinais ativos de fermentação, o risco é imediato
        if self.active_fermentation_signs {
            return WatermelonPrediction {
                days_remaining: 0.1,
                estimated_explosion_date: Local::now().date_naive(),
                risk_level: RiskLevel::Extreme,
                recommendation: String::from(
                    "CRITICAL: Active fermentation detected! Do not consume. Carefully dispose of it in a safe outdoor area before it bursts."
                ),
            };
        }

        let base_lifespan: f32 = 14.0; // Vida útil padrão em dias a 20°C
        let q10: f32 = 2.2;            // Coeficiente de aceleração biológica

        let temp_factor = if self.storage_temp_celsius <= 4.0 {
            0.15 // Refrigeração diminui drasticamente o decaimento
        } else {
            q10.powf((self.storage_temp_celsius - 20.0) / 10.0)
        };

        let mut adjusted_lifespan = base_lifespan / temp_factor;

        if self.rind_damaged {
            adjusted_lifespan *= 0.5; // Reduz à metade se a casca estiver danificada
        }

        // Calcula a data estimada para a explosão / perda total
        let rounded_lifespan_days = adjusted_lifespan.round() as i64;
        let estimated_explosion_date = self.purchase_date + Duration::days(rounded_lifespan_days);

        let days_remaining = adjusted_lifespan - self.days_since_purchase;
        let days_remaining_clamped = if days_remaining < 0.0 { 0.0 } else { days_remaining };

        let (risk_level, recommendation) = if days_remaining_clamped <= 0.5 {
            (
                RiskLevel::Extreme,
                String::from("EXTREME: The internal pressure is likely near maximum. Place in a secure outdoor area immediately.")
            )
        } else if days_remaining_clamped <= 3.0 {
            (
                RiskLevel::High,
                String::from("HIGH: Fermentation is actively occurring. Consume immediately or refrigerate now.")
            )
        } else if days_remaining_clamped <= 7.0 {
            (
                RiskLevel::Elevated,
                String::from("ELEVATED: Keep a close eye on it. Move to refrigerator if temperature rises.")
            )
        } else {
            (
                RiskLevel::Safe,
                String::from("SAFE: Your watermelon seems stable. Store in a cool place and enjoy!")
            )
        };

        WatermelonPrediction {
            days_remaining: days_remaining_clamped,
            estimated_explosion_date,
            risk_level,
            recommendation,
        }
    }
}

// --- Funções Auxiliares para Captura e Validação de Inputs ---

fn prompt_date(prompt: &str) -> NaiveDate {
    loop {
        print!("{}", prompt);
        let _ = io::stdout().flush();
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_ok() {
            let trimmed = input.trim();
            if let Ok(date) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
                return date;
            }
        }
        println!("Formato inválido! Por favor, utilize o formato AAAA-MM-DD (ex: 2026-06-05).");
    }
}

fn prompt_f32(prompt: &str) -> f32 {
    loop {
        print!("{}", prompt);
        let _ = io::stdout().flush();
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_ok() {
            if let Ok(val) = input.trim().parse::<f32>() {
                return val;
            }
        }
        println!("Valor inválido! Por favor, digite um número numérico válido (ex: 25.5).");
    }
}

fn prompt_bool(prompt: &str) -> bool {
    loop {
        print!("{}", prompt);
        let _ = io::stdout().flush();
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_ok() {
            match input.trim().to_uppercase().as_str() {
                "S" | "SIM" => return true,
                "N" | "NÃO" | "NAO" => return false,
                _ => println!("Entrada inválida! Por favor, responda com 'S' para Sim ou 'N' para Não."),
            }
        }
    }
}

fn main() {
    println!("====================================================");
    println!("     DETECTOR DE PRESSÃO E EXPLOSÃO DE MELANCIAS    ");
    println!("====================================================\n");

    // 1. Coleta e valida a data de compra
    let purchase_date = prompt_date("1. Digite a data de compra da melancia (AAAA-MM-DD): ");
    
    // Calcula quantos dias se passaram desde a compra até hoje
    let today = Local::now().date_naive();
    let duration = today.signed_duration_since(purchase_date);
    let days_since_purchase = duration.num_days() as f32;

    if days_since_purchase < 0.0 {
        println!("\n[AVISO]: Você inseriu uma data no futuro. O programa assumirá que ela foi comprada hoje.");
    }
    let days_since_purchase_clamped = if days_since_purchase < 0.0 { 0.0 } else { days_since_purchase };

    // 2. Coleta de dados ambientais e físicos
    let storage_temp_celsius = prompt_f32("2. Qual a temperatura média do local de armazenamento (em °C): ");
    let rind_damaged = prompt_bool("3. A casca possui alguma rachadura, batida física ou parte mole? (S/N): ");
    let active_fermentation_signs = prompt_bool("4. Apresenta sinais ativos de fermentação (vaza espuma, assobia ou estufa)? (S/N): ");

    // 3. Execução do algoritmo de predição
    let input_data = WatermelonInput {
        purchase_date,
        days_since_purchase: days_since_purchase_clamped,
        storage_temp_celsius,
        rind_damaged,
        active_fermentation_signs,
    };

    let prediction = input_data.predict_explosion_risk();

    // 4. Exibição do relatório de diagnóstico
    println!("\n================== DIAGNÓSTICO =====================");
    println!("Dias decorridos desde a compra: {:.1} dias", days_since_purchase_clamped);
    println!("Tempo estimado restante: {:.1} dias", prediction.days_remaining);
    
    if prediction.risk_level == RiskLevel::Extreme && prediction.days_remaining <= 0.1 {
        println!("Data estimada de colapso: IMINENTE (Hoje)");
    } else {
        println!("Data estimada de colapso: {}", prediction.estimated_explosion_date.format("%d/%m/%Y"));
    }
    
    println!("Nível de Risco: {:?}", prediction.risk_level);
    println!("----------------------------------------------------");
    println!("RECOMENDAÇÃO: {}", prediction.recommendation);
    println!("====================================================\n");

    // Manter o prompt aberto no executável Windows
    print!("Pressione Enter para sair...");
    let _ = io::stdout().flush();
    let mut temp = String::new();
    let _ = io::stdin().read_line(&mut temp);
}