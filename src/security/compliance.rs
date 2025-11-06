use crate::ComplianceCheck;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComplianceStandardId {
	Custom,
	Nist,
	Iso,
}

#[derive(Debug, Clone, Default)]
pub struct ComplianceSummary {
	pub total: usize,
	pub passed: usize,
	pub failed: usize,
}

pub fn make_check(standard: &str, requirement: &str, status: bool, details: &str) -> ComplianceCheck {
	ComplianceCheck {
		standard: standard.to_string(),
		requirement: requirement.to_string(),
		status,
		details: details.to_string(),
	}
}

pub fn all_passed(checks: &[ComplianceCheck]) -> bool {
	checks.iter().all(|c| c.status)
}

pub fn summarize(checks: &[ComplianceCheck]) -> ComplianceSummary {
	let mut s = ComplianceSummary::default();
	s.total = checks.len();
	for c in checks {
		if c.status { s.passed += 1; } else { s.failed += 1; }
	}
	s
}

pub fn id_to_str(id: ComplianceStandardId) -> &'static str {
	match id {
		ComplianceStandardId::Custom => "custom",
		ComplianceStandardId::Nist => "nist",
		ComplianceStandardId::Iso => "iso",
	}
}
