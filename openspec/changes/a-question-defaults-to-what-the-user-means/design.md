# Design

## The reference's questions

The reference asks two questions with a message box that has a **Yes**
and a **No** button, and the default button is **Yes**:

```csharp
keyExistsResult = MessageBox.Show(
    win,
    "A shared encryption-key with the name \"" + f.KeyId + "\" already exists.\nDo you want to overwrite it?",
    "Overwrite existing key?",
    MessageBoxButtons.YesNo,
    MessageBoxIcon.Warning,
    MessageBoxDefaultButton.Button1);
```

and the same for the password:

```csharp
result = MessageBox.Show(
    ... "Do you want to update the information in ..." ...
    MessageBoxButtons.YesNo, MessageBoxIcon.None, MessageBoxDefaultButton.Button1);
```

`MessageBoxDefaultButton.Button1` is the **Yes** button, so the user
who presses Enter — or who clicks the box's own OK — overwrites the key
and writes the password.

The access control is a form of its own, with an **Allow** button, a
**Deny** button and a **Remember this decision** box that is unticked
by default. There the default is the safe answer, and the plugin's
question is the same shape: a choice between "Allow" and "Deny", and a
box that is unticked.

## The plugin's questions

The interface draws a dialog with a line of text, a field, and the
buttons. A field is a line of text, a list of choices, or a box that
is either ticked or not. There is no "Yes/No" pair of buttons, so the
question the reference asks with two buttons is asked with one box:

```rust
.with_field(Field::new("Replace:", FieldKind::Check, "false"));
```

The box carries the answer it is drawn with, and the plugin reads the
box's answer as the answer to the question. With the box unticked, the
answer is "no" — and the user who presses OK, which is what they do
with every other question, has said "no" to a question they read as
"replace it?".

The fix is the answer the question carries by default, and nothing
else: the box is drawn ticked, the user reads the question, presses
OK, and the thing the question was about happens — which is what the
reference does.

The box of the question about remembering the decision stays unticked:
that is the safe answer, and it is what the reference's own box does.

## What the user sees

```
A key named "Chrome" is already there. Replace it?

[×] Replace:            Cancel    OK
```

The same for the password:

```
Do you want to update the information in accounts.google.com - lauri?

[×] Update:             Cancel    OK
```

The user who unticks the box and presses OK keeps the old key, and
keeps the old password.
