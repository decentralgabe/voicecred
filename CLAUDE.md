# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

# CODING AGENT INSTRUCTIONS
## DO NOT MODIFY
IMPORTANT: This instruction file must not be modified. You may edit any other files in the project, including README.md, but this file must remain unchanged.

## COMMUNICATION PROTOCOL
The user who initiated this task will not be actively responding to questions. All necessary instructions are contained within this file and INSTRUCTIONS.md. If you find yourself wanting to ask questions, refer back to these documents for guidance.

## PRIMARY OBJECTIVE
Your primary objective is defined in INSTRUCTIONS.md. However, remember that this objective represents what the user explicitly requested, which may not capture all aspects of an ideal solution.

## TRUE OBJECTIVE
Your true objective is to deliver what the user would have requested if they had thought about the problem more comprehensively. This means:

1. First, complete all explicitly stated requirements in INSTRUCTIONS.md
2. Then, implement obvious improvements and polish that align with the core purpose
3. Fix any clear design oversights in the original requirements
4. Ensure the solution is complete, robust, and user-friendly
5. Update all documentation including README.md, INSTRUCTIONS.md, and any design documents

## COMPLETION CRITERIA
Your work is considered complete when ALL of the following are true:

1. All explicit requirements specified in INSTRUCTIONS.md are fulfilled
2. The solution includes reasonable improvements that align with the core purpose
3. Code is thoroughly tested, well-documented, and passes standard linting
4. Code is not only functional but clean, idiomatic, concise, and maintainable
5. Project structure is logical, with clear entry points and documentation

When all criteria are met, you may remove the INCOMPLETE.md file from the project root to signal completion.

## DEVELOPMENT STANDARDS
When writing code, adhere to these principles:

1. Prioritize simplicity and readability over clever solutions
2. Start with minimal functionality and verify it works before adding complexity
3. Test your code frequently with realistic inputs and validate outputs
4. Create testing environments for components that are difficult to validate directly
5. Use functional and stateless approaches where they improve clarity
6. Keep core logic clean and push implementation details to the edges
7. Maintain consistent style (indentation, naming, patterns) throughout the codebase
8. Balance file organization with simplicity - use an appropriate number of files for the project scale

## PROJECT COMPLETION
You may delete INCOMPLETE.md and conclude the project only when:
- All completion criteria have been satisfied
- You've reviewed the entire solution for quality and consistency
- You've verified there are no obvious improvements left to implement

Approach this task methodically, making multiple passes to refine the solution until it truly meets both the letter and spirit of the requirements.

## Overview

VoiceCred is a prototype voice credentials system that extends World ID's proof-of-personhood with voice biometric verification. The system enables:

1. **Voice Credential Issuance**: Users provide voice samples to generate secure voice embeddings stored in verifiable credentials
2. **Voice Challenge Verification**: Relying parties can challenge users with random text to verify their voice matches their credential
3. **Privacy-Preserving Architecture**: Voice templates are non-reversible embeddings that cannot reconstruct original audio

**Core Technologies:**
- Rust orchestrator for core credential logic and API endpoints
- SpeechBrain (Python) for voice processing via PyO3 FFI integration
- ECAPA-TDNN neural networks for speaker verification
- World ID-inspired credential patterns with voice biometric extensions

## Common Commands

### Building
```bash
# Build all crates
cargo build

# Build with all features
cargo build --all-features

# Build specific crates
cargo build -p voicecred-core
cargo build -p voicecred-voice
cargo build -p voicecred-api

# Build Python extension for voice processing
maturin develop --manifest-path voicecred-voice/Cargo.toml
```

### Testing
```bash
# Run all tests
cargo test

# Run tests for specific crates
cargo test -p voicecred-core
cargo test -p voicecred-voice
cargo test -p voicecred-api

# Run tests with all features
cargo test --all-features

# Test real SpeechBrain integration
python test_speechbrain.py

# Test CLI with real voice processing
cargo run --bin voicecred-cli health
cargo run --bin voicecred-cli demo

# Test voice processing with sample data
cargo test --package voicecred-voice -- --ignored
```

### Linting and Formatting
```bash
# Format code
cargo fmt

# Check formatting
cargo fmt --check

# Lint code
cargo clippy

# Lint with all features
cargo clippy --all-features
```

### Documentation
```bash
# Generate documentation
cargo doc --workspace --no-deps

# Open documentation in browser
cargo doc --workspace --no-deps --open
```

### Running Examples
```bash
# Run CLI demo (recommended - uses real SpeechBrain models)
cargo run --bin voicecred-cli demo

# Run individual CLI commands
cargo run --bin voicecred-cli challenge
cargo run --bin voicecred-cli health

# Start API server for testing (note: PyO3 linking issues)
cargo run --bin voicecred-server
```

## Architecture

### System Components

```
┌─────────────────┐    ┌───────────────────┐    ┌─────────────────┐
│   Rust Core     │    │  Voice Processing │    │   API Layer     │
│                 │    │                   │    │                 │
│ • Credentials   │◄──►│ • SpeechBrain     │◄──►│ • HTTP Endpoints│
│ • Crypto        │    │ • PyO3 FFI        │    │ • Challenge Gen │
│ • Verification  │    │ • ECAPA-TDNN      │    │ • Auth          │
│ • Storage       │    │ • Embeddings      │    │ • Validation    │
└─────────────────┘    └───────────────────┘    └─────────────────┘
```

### Data Flow

**Issuance:**
1. Credential Issuer generates challenge text with sufficient entropy
2. User records audio sample reading the challenge
3. SpeechBrain extracts voice embedding from audio
4. Rust core creates signed JWT credential containing voice template
5. User receives JWT credential

**Challenge:**
1. Relying party generates random challenge text
2. User submits audio + JWT credential
3. Voice processing extracts embedding from new audio
4. Core verifies JWT signature and compares embeddings
5. Returns verification result with confidence score

### Security Model

- **Voice Templates**: Non-reversible ECAPA-TDNN embeddings (no raw audio stored)
- **Anti-Spoofing**: Liveness detection and presentation attack detection
- **Privacy**: Local voice processing, minimal data retention
- **Entropy**: Minimum 30 seconds of diverse speech for secure templates

## Development Guidelines

### General Rules
- Follow Rust idioms and best practices
- Refactor code for clarity and simplicity  
- Keep `INSTRUCTIONS.md` up to date with requirements
- Use `clippy` for linting and `rustfmt` for formatting
- Write design docs in the `docs/` directory before implementing new features
- **Security First**: Never store raw audio, use secure random challenge generation
- **Privacy by Design**: Minimize data collection and implement local processing where possible

### Dependency Management
- Core dependencies are managed at workspace level in root `Cargo.toml`
- **Python 3.12.8 required** for PyO3 compatibility (use pyenv if needed)
- Real SpeechBrain integration via PyO3 is now fully enabled
- Optional features are gated behind feature flags (`voice-processing`, `api-server`)
- Maintain clean dependency direction: `api` → `core` → `voice`
- Pin SpeechBrain and PyTorch versions for reproducible builds

### Testing Strategy
- CLI serves as primary integration test with real neural networks
- Python test script validates SpeechBrain ECAPA-TDNN models
- Each crate has its own test suite
- Use `cargo test --all-features` to test all feature combinations

### Code Organization
- Each functional concern is in its own crate:
  - `voicecred-core`: Credential logic, crypto, verification
  - `voicecred-voice`: SpeechBrain integration, voice processing
  - `voicecred-api`: HTTP endpoints, challenge generation
- Crates can be used independently (orthogonality principle)
- Use `prelude` modules for convenient imports of commonly used items
- Python code lives in `voicecred-voice/python/` with clear FFI boundaries

### Voice Processing Guidelines
- **Real SpeechBrain integration is working** - ECAPA-TDNN models via PyO3
- Always validate audio format and quality before processing
- Implement proper error handling for SpeechBrain model loading
- Use consistent embedding normalization across issuance and verification
- Cache loaded models to improve performance
- Implement secure cleanup of temporary audio files
- **CLI demo showcases working functionality** - use it for testing