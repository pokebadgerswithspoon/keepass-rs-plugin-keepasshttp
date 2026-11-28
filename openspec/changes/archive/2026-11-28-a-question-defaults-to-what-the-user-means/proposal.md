# Proposal

## Why

A browser could not use the plugin at all.

The plugin asks the user two questions whose answer the reference asks
for with a **Yes/No** box whose default button is **Yes**: whether a
key whose name is already there may be replaced, and whether a
password that differs from the one the entry carries may be written.

The plugin asks both with a **checkbox that is unticked**. The user
reads the question, clicks the button that says OK — which is what
they do with every other question — and the plugin reads the unticked
box as "no". The key is not replaced, and the password is not written.

For the browser it is worse than an answer that is not what the user
meant: the client that offered the key treats the refusal as a failed
association, and offers the key again. The plugin asks the same
question again, the user clicks OK again, and the client offers the
key again. The user is asked the same question for ever, and the
credential is never handed over.

The reference's default is the answer the user means: the question is
asked, the user presses OK, and the thing the question was about
happens.

## What Changes

- **The question of whether a key that is already there may be
  replaced is answered "yes" by default.** The user who presses OK
  replaces the key, as the reference's Yes/No box does.

- **The question of whether a password that differs may be written is
  answered "yes" by default.** The user who presses OK writes the
  password, as the reference's Yes/No box does.

- **The question of whether the decision is remembered is answered "no"
  by default.** That is what the reference's own box does, and it is
  the answer that keeps the plugin from handing a credential over
  again without asking.

## Capabilities

### Modified Capabilities

- `protocol`: the two questions the plugin asks the user about a
  client's key and a client's password, and what the question's
  default answer is.

The specification gains one requirement about the two questions'
default answers; the requirements that describe the questions
themselves stay as they are.

## Impact

- **Two questions change their default.** The fields the plugin asks
  with carry the answer they carry by default, and the questions are
  read the way the reference reads them.
- **Nothing else changes.** The cipher, the protocol's shapes, the
  access control and the options are as they were.
