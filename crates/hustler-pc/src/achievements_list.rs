//! What there is to achieve, and `achievements.txt`: a number and a percentage in each line. The launcher shows it, too.
//!
//! The names and texts are larp-more-better's (GPL-3.0, git.gtahub.pk/larp-more-better/larp-more-better); the names are not the game's own.
pub(crate) struct One {
    pub(crate) name: &'static str,
    pub(crate) about: &'static str,
    /// It says something of the story before it is unlocked.
    pub(crate) hidden: bool,
}

const fn one(name: &'static str, about: &'static str, hidden: bool) -> One {
    One { name, about, hidden }
}

pub(crate) const MANY: usize = 55;
/// In the order of the game's table. The first is for all the others.
pub(crate) const ALL: [One; MANY] = [
    one("King of Leonida", "Unlock all 54 others.", false),
    one("Keys Arrival", "Complete the opening story sequence in Leonida.", true),
    one("Fresh Out of Parole", "Reunite and establish a foothold on the coast.", true),
    one("First Score", "Pull off your first major job together.", true),
    one("Vice Lights", "Reach the Vice City chapter of the story.", true),
    one("Low Tide, High Stakes", "Finish the Grassrivers story arc.", true),
    one("Port Authority", "Complete the Port Gellhorn story chapter.", true),
    one("Into the Hills", "Complete the Mount Kalaga story chapter.", true),
    one("Neon Fallout", "Survive the mid-story turning point.", true),
    one("All Bets In", "Complete the penultimate heist setup.", true),
    one("Heat Wave", "Escape the state-wide crackdown.", true),
    one("Point of No Return", "Lock in your plan for the final job.", true),
    one("Sunset Over Vice", "Complete the main story finale.", true),
    one("State Champion", "Reach 100% total game completion across Leonida.", false),
    one("Daredevil Circuit", "Complete all 250 stunt challenges across the state.", false),
    one("Jack of All Trades", "Try all 9 distinct recreation and side activity types.", false),
    one("Deadeye Discipline", "Clear all 42 shooting range drills.", false),
    one("Airspace Ace", "Win all 14 drone race courses.", false),
    one("Street Legend", "Finish first in 20 sanctioned street and off-road races.", false),
    one("Clean Getaway", "Lose a maximum-level police pursuit.", false),
    one("Two-Lane Drift", "Hold a clean continuous drift at high speed.", false),
    one("Full Throttle", "Reach top speed in a tuned performance car.", false),
    one("Coastal Flyer", "Pilot an aircraft cleanly under key bridges.", false),
    one("Deep Water", "Explore the reefs and wrecks off the Leonida Keys.", false),
    one("Local Legends", "Complete all 8 stranger storylines across Leonida.", false),
    one("Good Samaritan", "Step in to resolve a roadside world encounter.", false),
    one("Night Owl", "Visit a club and take in a full late-night set.", false),
    one("Inner Calm", "Discover and complete all 18 meditation spots.", false),
    one("Picture Perfect", "Capture and save a scenic shot with Photo Studio.", false),
    one("Full Deck", "Assemble all 3 collectible card sets.", false),
    one("Checked In Everywhere", "Log in at all 100 social check-in landmarks.", false),
    one("Challenge Accepted", "Complete 50 gameplay and mastery challenges.", false),
    one("Custom Ride", "Fully upgrade a personal vehicle at a mod shop.", false),
    one("Fresh Fit", "Assemble a custom outfit across every apparel slot.", false),
    one("Motorhead", "Drive 100 unique vehicle models across Leonida.", false),
    one("Open Water", "Cross the channel on a personal watercraft.", false),
    one("Swamp Runner", "Navigate the wetlands at speed in an airboat.", false),
    one("Backcountry Tracker", "Observe rare wildlife in the northern wilds.", false),
    one("Silent Approach", "Clear an enemy compound without tripping an alarm.", false),
    one("Vault Cracker", "Crack all 5 regional bank vaults.", false),
    one("High Roller", "Win a big payout at a local wagering venue.", false),
    one("Cartographer", "Reveal all 52 map regions across Leonida.", false),
    one("Turf Cleared", "Shut down all 9 rival gang operations.", false),
    one("Partner Sync", "Execute a seamless dual-character takedown.", false),
    one("Bounty Hunter", "Bring in a high-value bail target alive.", false),
    one("Off the Grid", "Evade search helicopters from the wilderness.", true),
    one("Urban Legend", "Uncover a hidden Leonida urban myth encounter.", true),
    one("Crossroads", "Reach 500 cumulative world reputation choices.", false),
    one("Air Support", "Land a helicopter on a downtown skyscraper pad.", false),
    one("Precision Driver", "Finish a timed point-to-point run with zero collisions.", false),
    one("Arsenal Ready", "Customize a full loadout with optics and grips.", false),
    one("Dirty Money", "Collect 250,000 in marked bills.", false),
    one("Big Spender", "Spend 100,000 across shops and services.", false),
    one("Real Estate Mogul", "Acquire all 8 purchasable garages.", false),
    one("Scooter Duo", "Cruise 10 miles alongside your partner on scooters.", false),
];

/// The number the service has for one of them.
pub(crate) fn number(place: usize) -> u32 {
    if place == 0 { 1000 } else { place as u32 }
}

/// How much of each was done at best, as the file says.
pub(crate) fn read(text: &str) -> [u8; MANY] {
    let mut best = [0; MANY];
    for line in text.lines() {
        let mut words = line.split_whitespace().map(str::parse::<u32>);
        let (Some(Ok(of)), Some(Ok(percent))) = (words.next(), words.next()) else { continue };
        if let Some(i) = (0..MANY).find(|&i| number(i) == of) {
            best[i] = best[i].max(percent.min(100) as u8);
        }
    }
    best
}
