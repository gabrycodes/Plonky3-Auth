# Autenticazione Privacy-Preserving con Plonky3

Repository di sviluppo e prototipazione per l'attività di tirocinio sull'autenticazione tramite Zero-Knowledge Proofs in Plonky3.

## Prerequisiti

Il progetto fa riferimento a una copia locale di **Plonky3** posizionata nella cartella adiacente a questa repository (`../Plonky3`), testata sul commit `0d803737b681774186cd283b1fd2d8e493655c82`.

## Struttura del repository

- `primo_circuito_zk/`: Primo circuito minimale (`PinAir`) sviluppato per testare il workflow di Plonky3 (`BaseAir`, generazione della traccia, vincoli polinomiali in `Air::eval`, `prove` e `verify`).

## Esecuzione

```bash
cd primo_circuito_zk
cargo run --release
