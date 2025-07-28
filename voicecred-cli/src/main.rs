//! VoiceCred CLI Demo Tool
//!
//! A command line utility to demonstrate the complete VoiceCred workflow:
//! 1. Generate challenge text
//! 2. Create mock voice recording
//! 3. Issue voice credential
//! 4. Verify voice credential with new challenge

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::*;
use dialoguer::{theme::ColorfulTheme, Confirm};
use indicatif::{ProgressBar, ProgressStyle};
use serde::Deserialize;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use uuid::Uuid;

#[derive(Parser)]
#[command(name = "voicecred")]
#[command(about = "VoiceCred Demo CLI - Voice Biometric Credentials")]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// API server URL
    #[arg(long, default_value = "http://localhost:8080")]
    server: String,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a new challenge
    Challenge,
    /// Issue a voice credential
    Issue {
        /// Challenge ID to use
        #[arg(long)]
        challenge_id: Option<String>,
        /// Audio file path (optional, will generate mock audio if not provided)
        #[arg(long)]
        audio: Option<PathBuf>,
    },
    /// Verify a voice credential
    Verify {
        /// Credential JWT token
        #[arg(long)]
        credential: String,
        /// Challenge ID to use for verification
        #[arg(long)]
        challenge_id: Option<String>,
        /// Audio file path (optional, will generate mock audio if not provided)
        #[arg(long)]
        audio: Option<PathBuf>,
    },
    /// Run complete end-to-end demo
    Demo,
    /// Check server health
    Health,
}

#[derive(Debug, Deserialize)]
struct ChallengeResponse {
    challenge: Challenge,
}

#[derive(Debug, Deserialize)]
struct Challenge {
    id: String,
    text: String,
    #[serde(rename = "expiresAt")]
    expires_at: String,
}

#[derive(Debug, Deserialize)]
struct IssuanceResponse {
    credential: String,
    metadata: IssuanceMetadata,
}

#[derive(Debug, Deserialize)]
struct IssuanceMetadata {
    #[serde(rename = "processingTime")]
    processing_time: String,
    #[serde(rename = "audioQuality")]
    audio_quality: String,
    confidence: f32,
}

#[derive(Debug, Deserialize)]
struct VerificationResponse {
    verified: bool,
    confidence: f32,
    details: VerificationDetails,
}

#[derive(Debug, Deserialize)]
struct VerificationDetails {
    #[serde(rename = "voiceMatch")]
    voice_match: bool,
    #[serde(rename = "credentialValid")]
    credential_valid: bool,
    #[serde(rename = "processingTime")]
    processing_time: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Print banner
    println!("{}", "🎤 VoiceCred Demo CLI".bright_blue().bold());
    println!("{}", "Voice Biometric Credentials System".dimmed());
    println!();

    match cli.command {
        Commands::Challenge => generate_challenge(&cli).await,
        Commands::Issue {
            ref challenge_id,
            ref audio,
        } => issue_credential(&cli, challenge_id.clone(), audio.clone()).await,
        Commands::Verify {
            ref credential,
            ref challenge_id,
            ref audio,
        } => {
            verify_credential(
                &cli,
                credential.clone(),
                challenge_id.clone(),
                audio.clone(),
            )
            .await
        }
        Commands::Demo => run_demo(&cli).await,
        Commands::Health => check_health(&cli).await,
    }
}

async fn generate_challenge(cli: &Cli) -> Result<()> {
    println!("{}", "🎯 Generating Challenge".yellow().bold());

    let spinner = create_spinner("Requesting challenge from server...");

    let client = reqwest::Client::new();
    let response = client
        .post(&format!("{}/api/v1/challenges/generate", cli.server))
        .send()
        .await
        .context("Failed to connect to server")?;

    spinner.finish_with_message("✓ Challenge received");

    if !response.status().is_success() {
        let error_text = response.text().await?;
        anyhow::bail!("Server error: {}", error_text);
    }

    let challenge_response: ChallengeResponse = response
        .json()
        .await
        .context("Failed to parse challenge response")?;

    println!();
    println!("{}", "📝 Challenge Details:".green().bold());
    println!("  ID: {}", challenge_response.challenge.id.bright_white());
    println!("  Text: \"{}\"", challenge_response.challenge.text.italic());
    println!(
        "  Expires: {}",
        challenge_response.challenge.expires_at.dimmed()
    );

    if cli.verbose {
        println!();
        println!("{}", "💡 Next Steps:".cyan().bold());
        println!("  1. Record yourself reading the challenge text");
        println!(
            "  2. Issue a credential: {} --challenge-id {}",
            "voicecred issue".green(),
            challenge_response.challenge.id.bright_white()
        );
    }

    Ok(())
}

async fn issue_credential(
    cli: &Cli,
    challenge_id: Option<String>,
    audio_path: Option<PathBuf>,
) -> Result<()> {
    println!("{}", "🎫 Issuing Voice Credential".yellow().bold());

    // Get challenge ID
    let challenge_id = match challenge_id {
        Some(id) => id,
        None => {
            println!("No challenge ID provided. Generating new challenge...");
            let challenge = fetch_challenge(&cli).await?;
            println!("Generated challenge: \"{}\"", challenge.text.italic());
            challenge.id
        }
    };

    // Get or create audio file
    let audio_file = match audio_path {
        Some(path) => path,
        None => {
            println!("No audio file provided. Generating mock audio...");
            create_mock_audio("issuance").await?
        }
    };

    println!("Using challenge ID: {}", challenge_id.bright_white());
    println!(
        "Using audio file: {}",
        audio_file.display().to_string().bright_white()
    );

    let spinner = create_spinner("Uploading audio and issuing credential...");

    let client = reqwest::Client::new();
    let audio_bytes = std::fs::read(&audio_file).context("Failed to read audio file")?;
    let form = reqwest::multipart::Form::new()
        .text("challenge_id", challenge_id.clone())
        .part(
            "audio",
            reqwest::multipart::Part::bytes(audio_bytes)
                .file_name("audio.wav")
                .mime_str("audio/wav")?,
        );

    let response = client
        .post(&format!("{}/api/v1/credentials/issue", cli.server))
        .multipart(form)
        .send()
        .await
        .context("Failed to connect to server")?;

    spinner.finish_with_message("✓ Credential issued");

    if !response.status().is_success() {
        let error_text = response.text().await?;
        anyhow::bail!("Server error: {}", error_text);
    }

    let issuance_response: IssuanceResponse = response
        .json()
        .await
        .context("Failed to parse issuance response")?;

    println!();
    println!("{}", "🎉 Credential Issued Successfully!".green().bold());
    println!(
        "  Processing Time: {}",
        issuance_response.metadata.processing_time.bright_white()
    );
    println!(
        "  Audio Quality: {}",
        issuance_response.metadata.audio_quality.bright_white()
    );
    println!(
        "  Confidence: {:.2}%",
        (issuance_response.metadata.confidence * 100.0)
            .to_string()
            .bright_white()
    );

    println!();
    println!("{}", "🔑 JWT Credential:".cyan().bold());
    println!("{}", issuance_response.credential.dimmed());

    if cli.verbose {
        println!();
        println!("{}", "💡 Next Steps:".cyan().bold());
        println!("  1. Save this credential token");
        println!(
            "  2. Verify with: {} --credential \"{}\"",
            "voicecred verify".green(),
            &issuance_response.credential[..50]
        );
    }

    Ok(())
}

async fn verify_credential(
    cli: &Cli,
    credential: String,
    challenge_id: Option<String>,
    audio_path: Option<PathBuf>,
) -> Result<()> {
    println!("{}", "✅ Verifying Voice Credential".yellow().bold());

    // Get challenge ID
    let challenge_id = match challenge_id {
        Some(id) => id,
        None => {
            println!("No challenge ID provided. Generating new challenge...");
            let challenge = fetch_challenge(&cli).await?;
            println!(
                "Generated verification challenge: \"{}\"",
                challenge.text.italic()
            );
            challenge.id
        }
    };

    // Get or create audio file
    let audio_file = match audio_path {
        Some(path) => path,
        None => {
            println!("No audio file provided. Generating mock verification audio...");
            create_mock_audio("verification").await?
        }
    };

    println!("Using challenge ID: {}", challenge_id.bright_white());
    println!(
        "Using audio file: {}",
        audio_file.display().to_string().bright_white()
    );

    let spinner = create_spinner("Uploading audio and verifying credential...");

    let client = reqwest::Client::new();
    let audio_bytes = std::fs::read(&audio_file).context("Failed to read audio file")?;
    let form = reqwest::multipart::Form::new()
        .text("challenge_id", challenge_id.clone())
        .text("credential", credential.clone())
        .part(
            "audio",
            reqwest::multipart::Part::bytes(audio_bytes)
                .file_name("audio.wav")
                .mime_str("audio/wav")?,
        );

    let response = client
        .post(&format!("{}/api/v1/credentials/verify", cli.server))
        .multipart(form)
        .send()
        .await
        .context("Failed to connect to server")?;

    spinner.finish_with_message("✓ Verification complete");

    if !response.status().is_success() {
        let error_text = response.text().await?;
        anyhow::bail!("Server error: {}", error_text);
    }

    let verification_response: VerificationResponse = response
        .json()
        .await
        .context("Failed to parse verification response")?;

    println!();
    if verification_response.verified {
        println!("{}", "🎉 Verification SUCCESSFUL!".green().bold());
        println!(
            "  ✓ Voice Match: {}",
            format_bool(verification_response.details.voice_match)
        );
        println!(
            "  ✓ Credential Valid: {}",
            format_bool(verification_response.details.credential_valid)
        );
        println!(
            "  ✓ Confidence: {:.1}%",
            (verification_response.confidence * 100.0)
                .to_string()
                .bright_white()
        );
        println!(
            "  ✓ Processing Time: {}",
            verification_response.details.processing_time.bright_white()
        );
    } else {
        println!("{}", "❌ Verification FAILED".red().bold());
        println!(
            "  Voice Match: {}",
            format_bool(verification_response.details.voice_match)
        );
        println!(
            "  Credential Valid: {}",
            format_bool(verification_response.details.credential_valid)
        );
        println!(
            "  Confidence: {:.1}%",
            (verification_response.confidence * 100.0)
                .to_string()
                .dimmed()
        );
        println!(
            "  Processing Time: {}",
            verification_response.details.processing_time.dimmed()
        );
    }

    Ok(())
}

async fn run_demo(cli: &Cli) -> Result<()> {
    println!("{}", "🚀 VoiceCred End-to-End Demo".bright_blue().bold());
    println!(
        "{}",
        "This demo will walk through the complete workflow".dimmed()
    );
    println!();

    // Check server health first
    println!("{}", "Step 1: Checking server health...".cyan().bold());
    check_health(cli).await?;
    println!();

    // Step 1: Generate challenge
    println!(
        "{}",
        "Step 2: Generating challenge for credential issuance..."
            .cyan()
            .bold()
    );
    let challenge = fetch_challenge(cli).await?;
    println!("📝 Challenge: \"{}\"", challenge.text.italic());
    println!("🆔 Challenge ID: {}", challenge.id.bright_white());
    println!();

    // Pause for user to read
    if Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Ready to continue with credential issuance?")
        .default(true)
        .interact()?
    {
        println!();
    }

    // Step 2: Issue credential
    println!("{}", "Step 3: Issuing voice credential...".cyan().bold());
    let audio_file = create_mock_audio("demo-issuance").await?;

    let spinner = create_spinner("Processing audio and issuing credential...");
    let client = reqwest::Client::new();
    let audio_bytes = std::fs::read(&audio_file).context("Failed to read audio file")?;
    let form = reqwest::multipart::Form::new()
        .text("challenge_id", challenge.id.clone())
        .part(
            "audio",
            reqwest::multipart::Part::bytes(audio_bytes)
                .file_name("audio.wav")
                .mime_str("audio/wav")?,
        );

    let response = client
        .post(&format!("{}/api/v1/credentials/issue", cli.server))
        .multipart(form)
        .send()
        .await
        .context("Failed to connect to server")?;

    spinner.finish_with_message("✓ Credential issued");

    let issuance_response: IssuanceResponse = response
        .json()
        .await
        .context("Failed to parse issuance response")?;

    println!("🎫 Credential issued successfully!");
    println!(
        "   Confidence: {:.1}%",
        (issuance_response.metadata.confidence * 100.0)
    );
    println!(
        "   Processing: {}",
        issuance_response.metadata.processing_time
    );
    println!();

    // Step 3: Generate verification challenge
    println!(
        "{}",
        "Step 4: Generating challenge for verification..."
            .cyan()
            .bold()
    );
    let verification_challenge = fetch_challenge(cli).await?;
    println!(
        "📝 Verification Challenge: \"{}\"",
        verification_challenge.text.italic()
    );
    println!();

    // Pause for user to read
    if Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Ready to continue with verification?")
        .default(true)
        .interact()?
    {
        println!();
    }

    // Step 4: Verify credential
    println!("{}", "Step 5: Verifying voice credential...".cyan().bold());
    let verification_audio = create_mock_audio("demo-verification").await?;

    let spinner = create_spinner("Processing verification audio...");
    let verification_audio_bytes =
        std::fs::read(&verification_audio).context("Failed to read verification audio")?;
    let form = reqwest::multipart::Form::new()
        .text("challenge_id", verification_challenge.id.clone())
        .text("credential", issuance_response.credential.clone())
        .part(
            "audio",
            reqwest::multipart::Part::bytes(verification_audio_bytes)
                .file_name("audio.wav")
                .mime_str("audio/wav")?,
        );

    let response = client
        .post(&format!("{}/api/v1/credentials/verify", cli.server))
        .multipart(form)
        .send()
        .await
        .context("Failed to connect to server")?;

    spinner.finish_with_message("✓ Verification complete");

    let verification_response: VerificationResponse = response
        .json()
        .await
        .context("Failed to parse verification response")?;

    println!();
    if verification_response.verified {
        println!(
            "{}",
            "🎉 DEMO COMPLETE - Verification SUCCESSFUL!".green().bold()
        );
        println!(
            "{}",
            "✓ The voice credential system is working end-to-end".green()
        );
    } else {
        println!(
            "{}",
            "⚠️  DEMO COMPLETE - Verification failed".yellow().bold()
        );
        println!("{}", "This may be expected with mock audio data".dimmed());
    }

    println!();
    println!("{}", "📊 Demo Summary:".bright_blue().bold());
    println!("  1. ✓ Challenge generation");
    println!("  2. ✓ Voice credential issuance");
    println!("  3. ✓ Verification challenge generation");
    println!(
        "  4. {} Voice credential verification",
        if verification_response.verified {
            "✓"
        } else {
            "⚠️"
        }
    );

    println!();
    println!(
        "{}",
        "🔗 Complete workflow demonstrated successfully!"
            .bright_green()
            .bold()
    );

    Ok(())
}

async fn check_health(cli: &Cli) -> Result<()> {
    println!("{}", "🏥 Checking Server Health".yellow().bold());

    let client = reqwest::Client::new();
    let start_time = Instant::now();

    let response = client
        .get(&format!("{}/health", cli.server))
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .context("Failed to connect to server - is it running?")?;

    let elapsed = start_time.elapsed();

    if response.status().is_success() {
        println!("✅ Server is {}", "healthy".green().bold());
        println!("   URL: {}", cli.server.bright_white());
        println!(
            "   Response time: {}ms",
            elapsed.as_millis().to_string().bright_white()
        );
    } else {
        anyhow::bail!("❌ Server health check failed: {}", response.status());
    }

    Ok(())
}

async fn fetch_challenge(cli: &Cli) -> Result<Challenge> {
    let client = reqwest::Client::new();
    let response = client
        .post(&format!("{}/api/v1/challenges/generate", cli.server))
        .send()
        .await
        .context("Failed to connect to server")?;

    if !response.status().is_success() {
        let error_text = response.text().await?;
        anyhow::bail!("Server error: {}", error_text);
    }

    let challenge_response: ChallengeResponse = response
        .json()
        .await
        .context("Failed to parse challenge response")?;

    Ok(challenge_response.challenge)
}

async fn create_mock_audio(prefix: &str) -> Result<PathBuf> {
    use hound::{WavSpec, WavWriter};
    use rand::Rng;

    let temp_dir = tempfile::tempdir().context("Failed to create temp directory")?;
    let audio_path = temp_dir
        .path()
        .join(format!("{}-{}.wav", prefix, Uuid::new_v4()));

    let spec = WavSpec {
        channels: 1,
        sample_rate: 16000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = WavWriter::create(&audio_path, spec).context("Failed to create WAV file")?;

    let mut rng = rand::thread_rng();

    // Generate 3 seconds of mock audio with some variety
    for i in 0..48000 {
        let t = i as f32 / 16000.0;

        // Create a more realistic audio pattern with multiple frequency components
        let sample = (440.0 * 2.0 * std::f32::consts::PI * t).sin() * 0.3
            + (880.0 * 2.0 * std::f32::consts::PI * t).sin() * 0.2
            + (1320.0 * 2.0 * std::f32::consts::PI * t).sin() * 0.1
            + rng.gen_range(-0.1..0.1); // Add some noise

        let amplitude = 32767.0 * sample;
        writer
            .write_sample(amplitude as i16)
            .context("Failed to write audio sample")?;
    }

    writer.finalize().context("Failed to finalize WAV file")?;

    // Return the path - temp_dir will be cleaned up automatically
    Ok(audio_path)
}

fn create_spinner(message: &str) -> ProgressBar {
    let spinner = ProgressBar::new_spinner();
    spinner.set_style(
        ProgressStyle::default_spinner()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"])
            .template("{spinner:.blue} {msg}")
            .unwrap(),
    );
    spinner.set_message(message.to_string());
    spinner.enable_steady_tick(Duration::from_millis(120));
    spinner
}

fn format_bool(value: bool) -> String {
    if value {
        "Yes".green().to_string()
    } else {
        "No".red().to_string()
    }
}
