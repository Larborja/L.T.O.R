#pragma once

#include <string>

namespace ltor_desktop {

struct NavigationDecisionSummary {
  std::string requested_url;
  std::string normalized_scheme;
  std::string decision;
  std::string block_reason;
  std::string user_safe_message;
  bool can_retry_after_tor_ready;
  bool requires_user_confirmation;
  std::string bridge_mode;
};

struct NavigationEvaluationInput {
  bool tor_can_browse;
  bool new_identity_wipe_in_progress;
};

NavigationDecisionSummary evaluate_navigation_policy(const std::string& url,
                                                     const NavigationEvaluationInput& input);

bool navigation_is_permitted(const NavigationDecisionSummary& decision);

}  // namespace ltor_desktop
