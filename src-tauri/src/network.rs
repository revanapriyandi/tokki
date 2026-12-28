//! Mengetahui apakah koneksi internet saat ini berbayar atau berkuota (metered) menurut Windows.

#[cfg(windows)]
pub fn is_metered() -> bool {
    use windows::Networking::Connectivity::{NetworkCostType, NetworkInformation};

    let cost = NetworkInformation::GetInternetConnectionProfile()
        .and_then(|profile| profile.GetConnectionCost())
        .and_then(|cost| cost.NetworkCostType());
    matches!(cost, Ok(NetworkCostType::Fixed | NetworkCostType::Variable))
}

#[cfg(not(windows))]
pub fn is_metered() -> bool {
    false
}
