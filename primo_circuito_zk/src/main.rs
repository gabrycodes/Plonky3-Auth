mod config;
use config::make_config;

use p3_air::{Air, AirBuilder, BaseAir, WindowAccess};
use p3_baby_bear::BabyBear;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;
use p3_uni_stark::{prove, verify};

/// 1. DEFINIZIONE DEL CIRCUITO
pub struct PinAir;

impl<F> BaseAir<F> for PinAir {
    fn width(&self) -> usize {
        2 // Colonna 0: x (il PIN), Colonna 1: x^2 (valore intermedio)
    }

    fn num_public_values(&self) -> usize {
        2 // Due valori pubblici uno per il vincolo 2 e uno per il vincolo 3
    }
}

/// 2. EQUAZIONI DI VINCOLO (Lette da Prover e Verifier)
impl<AB: AirBuilder<F = BabyBear>> Air<AB> for PinAir {
    fn eval(&self, builder: &mut AB) {
        let main = builder.main();
        let row = main.current_slice();

        let x = row[0];
        let x_sq = row[1];
        let y1_pub = builder.public_values()[0];
        let y2_pub = builder.public_values()[1];

        // Vincolo 1: la colonna 1 deve essere davvero il quadrato della colonna 0
        builder.assert_eq(x_sq, x * x);

        // Vincolo 2: x^3 + x + 5 deve essere uguale al valore pubblico Y
        builder.assert_eq(x_sq * x + x + AB::Expr::from_u64(5), y1_pub);

        //Vincolo 3: x^4+2x=Y
        builder.assert_eq(x_sq * x_sq + AB::Expr::from_u64(2) * x, y2_pub);
    }
}

/// 3. GENERAZIONE DELLA TRACCIA (Eseguita solo dal Prover con il segreto)
fn generate_trace(secret_x: u64) -> RowMajorMatrix<BabyBear> {
    let x = BabyBear::from_u64(secret_x);
    let x_sq = x * x;

    // Plonky3 richiede una potenza di 2 come numero di righe (minimo 4)
    let num_rows = 32;
    let mut values = Vec::with_capacity(num_rows * 2);
    for _ in 0..num_rows {
        values.push(x);
        values.push(x_sq);
    }

    RowMajorMatrix::new(values, 2)
}

fn main() {
    let secret_pin = 3; // SEGRETO (noto solo al Prover)
    let public_y1 = 35; // PUBBLICO (3^3 + 3 + 5 = 35)
    let public_y2 = 87;

    let air = PinAir;
    let config = make_config();
    let trace = generate_trace(secret_pin);
    let public_values = vec![BabyBear::from_u64(public_y1), BabyBear::from_u64(public_y2)];

    // Genera la prova senza rivelare `secret_pin`
    let proof = prove(&config, &air, trace, &public_values).expect("Generazione prova fallita");
    println!("Prova generata con successo!");

    // Verifica la prova usando solo `public_y`
    match verify(&config, &air, &proof, &public_values) {
        Ok(()) => {
            println!("VERIFICA RIUSCITA! Il Prover conosce un PIN valido per Y = {public_y1} e Y2 = {public_y2}.")
        }
        Err(e) => println!("VERIFICA FALLITA: {e:?}"),
    }
}
