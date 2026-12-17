//! Tests for `SideCar::Assembly` (the SideCar Element's `Materia::Assembly`
//! declaration).
//!
//! `Assembly::Graph` must fold and validate, and the declaration must pass
//! `Check` with every material carrying an address.

Backplane::Element_Assembly_Test!(SideCar, "SideCar");
