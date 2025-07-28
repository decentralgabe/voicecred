# VoiceCred CLI Demo

This document shows how to use the VoiceCred CLI utility to demonstrate the complete voice credential workflow.

## Prerequisites

1. **Start the API server**:
   ```bash
   cargo run -p voicecred-api
   ```

2. **Build the CLI** (if not already built):
   ```bash
   cargo build -p voicecred-cli
   ```

## Quick Demo Commands

### Check Server Health
```bash
cargo run -p voicecred-cli -- health
```

### Generate Challenge
```bash
cargo run -p voicecred-cli -- challenge
```

### Issue Credential (with mock audio)
```bash
# Using auto-generated challenge and mock audio
cargo run -p voicecred-cli -- issue

# Using specific challenge ID
cargo run -p voicecred-cli -- issue --challenge-id "uuid-from-challenge-command"
```

### Verify Credential
```bash
# Using auto-generated challenge and mock audio
cargo run -p voicecred-cli -- verify --credential "jwt-token-from-issue-command"

# Using specific challenge ID
cargo run -p voicecred-cli -- verify --credential "jwt-token" --challenge-id "uuid-from-challenge"
```

### Complete End-to-End Demo
```bash
# Run the full workflow demonstration
cargo run -p voicecred-cli -- demo
```

## Example Session

Here's what a complete demo session looks like:

```bash
# 1. Check server health
$ cargo run -p voicecred-cli -- health
🏥 Checking Server Health
✅ Server is healthy
   URL: http://localhost:8080
   Response time: 15ms

# 2. Run complete demo
$ cargo run -p voicecred-cli -- demo
🚀 VoiceCred End-to-End Demo
This demo will walk through the complete workflow

Step 1: Checking server health...
🏥 Checking Server Health
✅ Server is healthy
   URL: http://localhost:8080
   Response time: 12ms

Step 2: Generating challenge for credential issuance...
📝 Challenge: "The quick brown fox jumps over the lazy dog near the riverbank"
🆔 Challenge ID: 550e8400-e29b-41d4-a716-446655440000

? Ready to continue with credential issuance? › yes

Step 3: Issuing voice credential...
✓ Credential issued
🎫 Credential issued successfully!
   Confidence: 95.0%
   Processing: 1.2s

Step 4: Generating challenge for verification...
📝 Verification Challenge: "Pack my box with five dozen liquor jugs"

? Ready to continue with verification? › yes

Step 5: Verifying voice credential...
✓ Verification complete

🎉 DEMO COMPLETE - Verification SUCCESSFUL!
✓ The voice credential system is working end-to-end

📊 Demo Summary:
  1. ✓ Challenge generation
  2. ✓ Voice credential issuance
  3. ✓ Verification challenge generation
  4. ✓ Voice credential verification

🔗 Complete workflow demonstrated successfully!
```

## Using Real Audio Files

You can also use real WAV files instead of generated mock audio:

```bash
# Issue credential with real audio
cargo run -p voicecred-cli -- issue --audio recording.wav --challenge-id "uuid"

# Verify with real audio
cargo run -p voicecred-cli -- verify --credential "jwt-token" --audio verification.wav
```

## Verbose Output

Add `--verbose` flag for additional details:

```bash
cargo run -p voicecred-cli -- demo --verbose
```

## Different Server

To test against a different server:

```bash
cargo run -p voicecred-cli -- --server http://example.com:8080 health
```

## Troubleshooting

### Server Not Running
```
❌ Failed to connect to server - is it running?
```
**Solution**: Start the API server with `cargo run -p voicecred-api`

### Server Error
Check the server logs for detailed error information.

### Mock Audio Issues
The CLI generates mock WAV files automatically. If you see audio-related errors, ensure the temp directory is writable.

## Technical Details

- **Mock Audio**: 3-second WAV files with synthesized tones and noise
- **Challenge Generation**: Cryptographically secure random text
- **JWT Tokens**: Ed25519 signed credentials with voice embeddings  
- **Voice Processing**: Currently uses placeholder embeddings (awaiting PyO3 Python 3.13 support)

This demo proves the complete architecture works end-to-end, ready for real SpeechBrain integration once Python dependencies are resolved.