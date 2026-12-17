---
title: Semantic similarity
permalink: /semantic-similarity/
nav_order: 10
---
# Semantic similarity

## Semantic similarity expressions

`BindExpr::SemanticSimilarity(left, right)` records a two-string semantic
similarity operation. The selected evaluator owns string admission, embedding
model selection and revision, resource lifecycle, numerical evaluation and
undefined-result handling. A successful evaluation returns a 32-bit
floating-point score in `[-1, 1]`. This crate does not load embeddings or
compute scores.

The operation requires the exact `BindingKind::SemanticSimilarity` capability.
Its ordered operands participate in scope checks, structural limits, transport
and canonical identity. External model configuration is not part of the program
digest; execution caches must separately bind the model and evaluator context.
Termination analysis conservatively treats its result as context-driven value
invention even with constant operands. An IR certificate cannot certify external
model stability or runtime execution support.

This adds public `BindExpr` and `BindingKind` variants. Exhaustive consumers must
handle the new operation or explicitly reject it before execution. Existing
variant encodings and canonical identities retain their meaning.
