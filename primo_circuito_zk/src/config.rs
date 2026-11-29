use p3_baby_bear::BabyBear;
use p3_challenger::{HashChallenger, SerializingChallenger32};
use p3_commit::ExtensionMmcs;
use p3_dft::Radix2DitParallel;
use p3_field::extension::BinomialExtensionField;
use p3_fri::{FriParameters, HidingFriPcs};
use p3_keccak::Keccak256Hash;
use p3_merkle_tree::MerkleTreeHidingMmcs;
use p3_symmetric::{CompressionFunctionFromHasher, SerializingHasher};
use p3_uni_stark::StarkConfig;
use rand::rngs::{StdRng, SysRng};
use rand::SeedableRng;

// ---------------------------------------------------------------------
// CONFIGURAZIONE
// ---------------------------------------------------------------------
pub type Val = BabyBear; // FF (31 bit, veloce)
type Challenge = BinomialExtensionField<Val, 4>; // campo esteso per le sfide casuali

type ByteHash = Keccak256Hash; // hash (byte -> digest da 32 byte)
type FieldHash = SerializingHasher<ByteHash>; // permette a ByteHash di hashare elementi del campo
type Compress = CompressionFunctionFromHasher<ByteHash, 2, 32>; // unisce 2 nodi del Merkle tree
                                                                // (la root del Merkle Tree è il commitment)

// Merkle tree che aggiunge 4 valori casuali (salt) a ogni foglia per nascondere i dati.
type ValMmcs = MerkleTreeHidingMmcs<Val, u8, FieldHash, Compress, StdRng, 2, 32, 4>;
type ChallengeMmcs = ExtensionMmcs<Val, Challenge, ValMmcs>;
type Pcs = HidingFriPcs<Val, Radix2DitParallel<Val>, ValMmcs, ChallengeMmcs, StdRng>; // Polinomial Commitment Scheme
type Challenger = SerializingChallenger32<Val, HashChallenger<u8, ByteHash, 32>>;
pub type MyConfig = StarkConfig<Pcs, Challenge, Challenger>;

/// Seed totalmente casuale (System Randomness o salt), usata per le maschere.
fn os_rng() -> StdRng {
    StdRng::try_from_rng(&mut SysRng).expect("Errore os_rng")
}

pub fn make_config() -> MyConfig {
    let val_mmcs = ValMmcs::new(
        FieldHash::new(ByteHash {}),
        Compress::new(ByteHash {}),
        0,
        os_rng(),
    );
    let challenge_mmcs = ChallengeMmcs::new(val_mmcs.clone());

    let fri_params = FriParameters::new_testing(challenge_mmcs, 2);

    let pcs = Pcs::new(
        Radix2DitParallel::default(),
        val_mmcs,
        fri_params,
        4,
        os_rng(),
    );
    MyConfig::new(pcs, Challenger::from_hasher(vec![], ByteHash {}))
}

/// Come `make_config`, ma con i tre parametri FRI passati dal chiamante (permette di variarli nei test).
/// Gli altri parametri restano fissi: `log_final_poly_len = 2`, `max_log_arity = 1`,
/// nessun PoW sulle fasi di commit e di batching.
#[allow(dead_code)] // usata solo dagli esperimenti in tests/fri_parameters.rs, non da main.rs
pub fn make_config_with(log_blowup: usize, num_queries: usize, query_pow_bits: usize) -> MyConfig {
    let val_mmcs = ValMmcs::new(
        FieldHash::new(ByteHash {}),
        Compress::new(ByteHash {}),
        0,
        os_rng(),
    );
    let challenge_mmcs = ChallengeMmcs::new(val_mmcs.clone());

    let fri_params = FriParameters {
        log_blowup,
        log_final_poly_len: 2,
        max_log_arity: 1,
        num_queries,
        batch_proof_of_work_bits: 0,
        commit_proof_of_work_bits: 0,
        query_proof_of_work_bits: query_pow_bits,
        mmcs: challenge_mmcs,
    };

    let pcs = Pcs::new(
        Radix2DitParallel::default(),
        val_mmcs,
        fri_params,
        4,
        os_rng(),
    );
    MyConfig::new(pcs, Challenger::from_hasher(vec![], ByteHash {}))
}
