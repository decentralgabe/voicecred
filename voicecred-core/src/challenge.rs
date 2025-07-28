//! Challenge generation and validation for voice credentials

use crate::error::{Result, VoiceCredError};
use chrono::{DateTime, Duration, Utc};
use rand::{thread_rng, seq::SliceRandom, Rng};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Challenge text for voice verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Challenge {
    /// Unique challenge identifier
    pub id: Uuid,
    /// Text to be read by the user
    pub text: String,
    /// Phonetic entropy in bits
    pub entropy_bits: u32,
    /// Phoneme diversity score (0.0 to 1.0)
    pub phoneme_diversity: f32,
    /// Challenge creation timestamp
    pub created_at: DateTime<Utc>,
    /// Challenge expiration timestamp
    pub expires_at: DateTime<Utc>,
    /// Whether this challenge has been used
    pub used: bool,
    /// Language code (e.g., "en", "es")
    pub language: String,
}

impl Challenge {
    /// Create a new challenge
    pub fn new(
        text: String,
        entropy_bits: u32,
        phoneme_diversity: f32,
        expires_in: Duration,
        language: String,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            text,
            entropy_bits,
            phoneme_diversity,
            created_at: now,
            expires_at: now + expires_in,
            used: false,
            language,
        }
    }

    /// Check if the challenge is still valid (not expired and not used)
    pub fn is_valid(&self) -> bool {
        !self.used && Utc::now() < self.expires_at
    }

    /// Mark the challenge as used
    pub fn mark_used(&mut self) {
        self.used = true;
    }

    /// Check if the challenge has expired
    pub fn is_expired(&self) -> bool {
        Utc::now() >= self.expires_at
    }

    /// Get the remaining time until expiration
    pub fn time_remaining(&self) -> Option<Duration> {
        let now = Utc::now();
        if now < self.expires_at {
            Some(self.expires_at - now)
        } else {
            None
        }
    }
}

/// Challenge generator for creating secure voice challenges
#[derive(Debug)]
pub struct ChallengeGenerator {
    /// Minimum entropy requirement in bits
    min_entropy: u32,
    /// Minimum phoneme diversity score
    min_diversity: f32,
    /// Default challenge expiration time
    default_expiry: Duration,
    /// Pool of high-entropy phrases
    phrase_pool: Vec<String>,
    /// Phoneme frequency map for diversity calculation
    phoneme_map: HashMap<char, f32>,
}

impl ChallengeGenerator {
    /// Create a new challenge generator with default settings
    pub fn new() -> Self {
        let phrase_pool = vec![
            "The quick brown fox jumps over the lazy dog near the riverbank".to_string(),
            "Pack my box with five dozen liquor jugs for the winter celebration".to_string(),
            "Bright vixens jump quickly over the frozen ground beneath tall pine trees".to_string(),
            "Six big devils from Japan quickly forgot how to waltz on the frozen lake".to_string(),
            "The five boxing wizards jump quickly through the magical portal".to_string(),
            "Crazy Frederick bought many very exquisite opal jewels from the merchant".to_string(),
            "How vexingly quick daft zebras jump through the misty morning fog".to_string(),
            "Jinxed wizards pluck ivy from the big quilt in the enchanted garden".to_string(),
            "The job requires extra pluck and zeal from every young wage worker".to_string(),
            "My faxed joke won a pager in the cable TV quiz show competition".to_string(),
        ];

        // Simplified phoneme frequency map (in practice, would be more comprehensive)
        let phoneme_map = Self::create_phoneme_map();

        Self {
            min_entropy: 128,
            min_diversity: 0.6,
            default_expiry: Duration::hours(1),
            phrase_pool,
            phoneme_map,
        }
    }

    /// Create a new challenge generator with custom settings
    pub fn with_settings(min_entropy: u32, min_diversity: f32, default_expiry: Duration) -> Self {
        let mut generator = Self::new();
        generator.min_entropy = min_entropy;
        generator.min_diversity = min_diversity;
        generator.default_expiry = default_expiry;
        generator
    }

    /// Generate a new challenge with default expiration
    pub fn generate(&self) -> Result<Challenge> {
        self.generate_with_expiry(self.default_expiry)
    }

    /// Generate a new challenge with custom expiration
    pub fn generate_with_expiry(&self, expires_in: Duration) -> Result<Challenge> {
        let text = self.select_high_entropy_text()?;
        let entropy = self.calculate_phonetic_entropy(&text);
        let diversity = self.calculate_phoneme_diversity(&text);

        if entropy < self.min_entropy {
            return Err(VoiceCredError::internal(format!(
                "Generated text has insufficient entropy: {} < {}",
                entropy, self.min_entropy
            )));
        }

        if diversity < self.min_diversity {
            return Err(VoiceCredError::internal(format!(
                "Generated text has insufficient phoneme diversity: {} < {}",
                diversity, self.min_diversity
            )));
        }

        Ok(Challenge::new(
            text,
            entropy,
            diversity,
            expires_in,
            "en".to_string(),
        ))
    }

    /// Generate a custom challenge with specific text
    pub fn generate_custom(&self, text: String, expires_in: Duration) -> Result<Challenge> {
        let entropy = self.calculate_phonetic_entropy(&text);
        let diversity = self.calculate_phoneme_diversity(&text);

        Ok(Challenge::new(
            text,
            entropy,
            diversity,
            expires_in,
            "en".to_string(),
        ))
    }

    /// Select high-entropy text from the phrase pool
    fn select_high_entropy_text(&self) -> Result<String> {
        let mut rng = thread_rng();
        
        // Optionally combine multiple phrases for higher entropy
        if rng.gen_bool(0.3) {
            // 30% chance to combine two phrases
            let phrase1 = self.phrase_pool.choose(&mut rng)
                .ok_or_else(|| VoiceCredError::internal("Empty phrase pool"))?;
            let phrase2 = self.phrase_pool.choose(&mut rng)
                .ok_or_else(|| VoiceCredError::internal("Empty phrase pool"))?;
            
            Ok(format!("{}. {}", phrase1, phrase2))
        } else {
            // 70% chance to use a single phrase
            self.phrase_pool.choose(&mut rng)
                .cloned()
                .ok_or_else(|| VoiceCredError::internal("Empty phrase pool"))
        }
    }

    /// Calculate phonetic entropy of text (simplified implementation)
    fn calculate_phonetic_entropy(&self, text: &str) -> u32 {
        // Simplified entropy calculation based on character diversity
        let mut char_counts = HashMap::new();
        let text_lower = text.to_lowercase();
        
        for ch in text_lower.chars() {
            if ch.is_alphabetic() {
                *char_counts.entry(ch).or_insert(0) += 1;
            }
        }

        if char_counts.is_empty() {
            return 0;
        }

        let total_chars = char_counts.values().sum::<i32>() as f32;
        let mut entropy = 0.0;

        for &count in char_counts.values() {
            let probability = count as f32 / total_chars;
            entropy -= probability * probability.log2();
        }

        // Scale entropy to approximate phonetic entropy in bits
        (entropy * text_lower.len() as f32 * 0.5) as u32
    }

    /// Calculate phoneme diversity score
    fn calculate_phoneme_diversity(&self, text: &str) -> f32 {
        let text_lower = text.to_lowercase();
        let mut unique_phonemes = std::collections::HashSet::new();
        
        for ch in text_lower.chars() {
            if self.phoneme_map.contains_key(&ch) {
                unique_phonemes.insert(ch);
            }
        }

        // Diversity score based on unique phonemes vs total possible
        unique_phonemes.len() as f32 / self.phoneme_map.len() as f32
    }

    /// Create simplified phoneme frequency map
    fn create_phoneme_map() -> HashMap<char, f32> {
        let mut map = HashMap::new();
        
        // Vowels
        map.insert('a', 8.12);
        map.insert('e', 12.02);
        map.insert('i', 6.97);
        map.insert('o', 7.68);
        map.insert('u', 2.88);
        
        // Common consonants
        map.insert('r', 5.99);
        map.insert('t', 9.06);
        map.insert('n', 6.75);
        map.insert('s', 6.33);
        map.insert('l', 4.03);
        map.insert('c', 2.78);
        map.insert('d', 4.25);
        map.insert('p', 1.93);
        map.insert('m', 2.41);
        map.insert('h', 6.09);
        map.insert('g', 2.02);
        map.insert('b', 1.29);
        map.insert('f', 2.23);
        map.insert('y', 1.97);
        map.insert('w', 2.36);
        map.insert('k', 0.77);
        map.insert('v', 0.98);
        map.insert('x', 0.15);
        map.insert('z', 0.07);
        map.insert('j', 0.15);
        map.insert('q', 0.10);
        
        map
    }
}

impl Default for ChallengeGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_challenge_creation() {
        let text = "The quick brown fox jumps over the lazy dog".to_string();
        let challenge = Challenge::new(
            text.clone(),
            128,
            0.8,
            Duration::hours(1),
            "en".to_string(),
        );

        assert_eq!(challenge.text, text);
        assert_eq!(challenge.entropy_bits, 128);
        assert!((challenge.phoneme_diversity - 0.8).abs() < 1e-6);
        assert_eq!(challenge.language, "en");
        assert!(!challenge.used);
        assert!(challenge.is_valid());
    }

    #[test]
    fn test_challenge_expiration() {
        let mut challenge = Challenge::new(
            "test".to_string(),
            64,
            0.5,
            Duration::milliseconds(1),
            "en".to_string(),
        );

        // Wait for expiration
        std::thread::sleep(std::time::Duration::from_millis(2));
        
        assert!(challenge.is_expired());
        assert!(!challenge.is_valid());
        assert!(challenge.time_remaining().is_none());
    }

    #[test]
    fn test_challenge_usage() {
        let mut challenge = Challenge::new(
            "test".to_string(),
            64,
            0.5,
            Duration::hours(1),
            "en".to_string(),
        );

        assert!(challenge.is_valid());
        challenge.mark_used();
        assert!(!challenge.is_valid());
    }

    #[test]
    fn test_challenge_generator() {
        let generator = ChallengeGenerator::new();
        let challenge = generator.generate().unwrap();

        assert!(!challenge.text.is_empty());
        assert!(challenge.entropy_bits >= 128);
        assert!(challenge.phoneme_diversity >= 0.6);
        assert!(challenge.is_valid());
    }

    #[test]
    fn test_entropy_calculation() {
        let generator = ChallengeGenerator::new();
        
        // Simple text should have lower entropy
        let entropy1 = generator.calculate_phonetic_entropy("aaa");
        let entropy2 = generator.calculate_phonetic_entropy("the quick brown fox");
        
        assert!(entropy2 > entropy1);
    }

    #[test]
    fn test_phoneme_diversity() {
        let generator = ChallengeGenerator::new();
        
        // Text with more diverse letters should have higher diversity
        let diversity1 = generator.calculate_phoneme_diversity("aaa");
        let diversity2 = generator.calculate_phoneme_diversity("abcdefghijklmnop");
        
        assert!(diversity2 > diversity1);
    }
}