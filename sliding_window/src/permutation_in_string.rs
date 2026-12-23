/// Store the frequency at the hash indexes of the target word (s1) and reference (s2) in 2 diff array
/// (target, window) and then compare them. Initially in a loop count the freq of the letters in target
/// arr, and then in the window maintain a window of s1.len() in s2 and add the frequency of element
/// inside the window, and subtract the freq of element outside the window. Start from s1.len()..s2.len()
/// so you can do i - s1.len() safely.
pub fn check_inclusion(word: String, sample: String) -> bool {
    let (word, sample) = (word.as_bytes(), sample.as_bytes());
    let wl = word.len();
    if sample.len() < wl {
        return false;
    }
    let mut target = [0u8; 26];
    let mut window = [0u8; 26];
    for i in 0..wl {
        target[(word[i] - b'a') as usize] += 1;
        window[(sample[i] - b'a') as usize] += 1;
    }
    if target == window {
        return true;
    }
    for i in wl..sample.len() {
        window[(sample[i] - b'a') as usize] += 1;
        window[(sample[i - wl] - b'a') as usize] -= 1;
        if target == window {
            return true;
        }
    }
    false
}

#[test]
fn test_check_inclusion() {
    let s1: String = "ab".to_string();
    let s2: String = "eidboaoo".to_string();
    assert!(!check_inclusion(s1, s2));
}
