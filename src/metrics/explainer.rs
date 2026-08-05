use crate::solve::types::RecommendedParams;
use crate::hardware::HardwareProfile;
use crate::tune::gguf::GgufHeader;

pub struct Explanation {
    pub phase_explanations: Vec<String>,
    pub total: String,
}

pub fn explain_parameters(
    _params: &RecommendedParams,
    _gguf: &GgufHeader,
    _hardware: &HardwareProfile,
) -> Explanation {
    todo!("Task 4: implement explanation")
}
