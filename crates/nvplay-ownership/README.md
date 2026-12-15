# nvplay-ownership

The ownership record and its validation.

The record says that a store account owns the game and which data folder that covers. This crate defines the record and decides whether it is still valid. It has no network and no store dependencies, so the engine does not inherit them. Store sign-in lives in Raul.

The offline period is an open decision; the default is 30 days.
