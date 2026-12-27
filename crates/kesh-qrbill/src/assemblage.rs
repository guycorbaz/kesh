//! L'assemblage de plusieurs PDF en un seul (Story 80-5b, #223) : à écrire.

use crate::types::QrBillError;

/// Toutes les pages de `documents`, dans l'ordre, en un seul PDF.
///
/// # Errors
/// Toujours, tant que l'assemblage n'est pas écrit.
pub fn assembler(_documents: &[Vec<u8>]) -> Result<Vec<u8>, QrBillError> {
    Err(QrBillError::PdfGeneration("à écrire".into()))
}
