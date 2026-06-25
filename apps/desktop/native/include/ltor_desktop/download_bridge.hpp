#pragma once

#include <string>

namespace ltor_desktop {

struct DownloadEvaluationInput {
  bool tor_can_browse;
  bool new_identity_wipe_in_progress;
};

struct DownloadDecisionSummary {
  std::string requested_url;
  std::string decision;
  std::string risk_level;
  std::string resume_mode;
  bool metadata_persistence_allowed;
  std::string user_safe_message;
  bool requires_user_confirmation;
  bool wipe_on_new_identity;
  std::string bridge_mode;
};

DownloadDecisionSummary evaluate_download_policy(const std::string& url,
                                                 const DownloadEvaluationInput& input);

bool download_is_permitted(const DownloadDecisionSummary& decision);

bool is_likely_download_url(const std::string& url);

}  // namespace ltor_desktop
