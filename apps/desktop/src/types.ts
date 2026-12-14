export interface StatusSummary {
  total_concepts: number;
  total_quizzes: number;
  due_now: number;
  due_within_7_days: number;
  total_xp: number;
  current_streak: number;
  /** Banked streak freezes (max 2); +1 per 7-day flame milestone. */
  streak_freezes?: number;
  /** Whether today's Daily Learning Flame is already lit. */
  flame_lit_today?: boolean;
  today_stages_completed: number;
  /** Lifetime Builder XP from "Applied to Repo" check-offs (+40 each). */
  builder_xp?: number;
  /** Concepts checked off as applied to a repo. */
  repo_applies?: number;
  /** Slop Shield blocks during today's local calendar day (SQLite slop_log). */
  slop_blocked_today?: number;
}

export interface SkillLevel {
  domain: string;
  label: string;
  xp: number;
  level: number;
  progress_pct: number;
  concepts_count: number;
}

export interface RealWorldCase {
  company_or_system: string;
  problem: string;
  how_concept_solves_it: string;
  interview_pitch: string;
}

export interface ConceptSummary {
  id: string;
  slug: string;
  title: string;
  skill_domain: string;
  category: string;
  difficulty: string;
  signal_score: number;
  tldr: string;
  mental_model: string;
  mermaid_diagram: string;
  key_takeaways?: string[];
  real_world_cases: RealWorldCase[];
  wiki_path: string;
  source_name: string;
  source_url: string;
  duration_secs?: number | null;
  clip_path: string | null;
  tags: string[];
  learned_at: string;
}

export interface StoredQuiz {
  id: string;
  concept_slug: string;
  concept_title: string;
  skill_domain: string;
  question_type: string;
  prompt: string;
  options: string[];
  correct_index: number;
  explanation: string;
  xp_reward: number;
}

export interface ReviewItem {
  concept_slug: string;
  title: string;
  skill_domain: string;
  tldr: string;
  mermaid_diagram: string;
  due_at: string;
  reps: number;
  wiki_path: string;
}

export interface ProjectHintRecord {
  id: string;
  project_name: string;
  file_context: string;
  concept_slug: string;
  concept_title: string;
  concept_tldr: string;
  wiki_path: string;
  similarity_score: number;
  user_feedback: string | null;
  shown_at: string;
}

export interface SystemSnapshot {
  captured_at: string;
  cpu_usage_percent: number;
  ram_used_gb: number;
  ram_total_gb: number;
  ram_usage_percent: number;
  swap_used_gb: number;
  memory_pressure: string;
  thermal_level: string;
  on_ac_power: boolean;
  battery_percent: number | null;
  ollama_running: boolean;
  ollama_rss_mb: number;
  ollama_cpu_percent: number;
}

export interface TelemetrySummary {
  total_runs: number;
  local_runs: number;
  cloud_runs: number;
  overloaded_events: number;
  peak_ollama_rss_mb: number;
  avg_local_latency_ms: number;
}

export interface ReadinessCheck {
  key: string;
  label: string;
  passed: boolean;
  weight: number;
  detail: string;
}

export interface ProjectReadinessReport {
  id: string;
  name: string;
  role_focus: string;
  core_pain_solved: string;
  target_stack: string[];
  repo_url: string | null;
  live_url: string | null;
  demo_url?: string | null;
  case_study_url?: string | null;
  showcase?: boolean;
  completeness_pct: number;
  ship_verdict: string;
  ready_to_deploy: boolean;
  git_branch: string | null;
  uncommitted_files: number;
  days_since_last_commit: number | null;
  checks: ReadinessCheck[];
  concrete_next_step: string;
  improvements: string[];
}

export interface CourseProgressView {
  id: string;
  platform: string;
  title: string;
  skill_domain: string;
  completed_lessons: number;
  total_lessons: number;
  progress_pct: number;
  resume_url: string;
  last_lesson: string | null;
  last_studied_at: string | null;
  stale_days: number | null;
  nudge: string | null;
}

export interface JobHuntSummary {
  resume_score: number | null;
  linkedin_score: number | null;
  github_score: number | null;
  market_postings: number;
  total_applied: number;
  applied_this_week: number;
  weekly_target: number;
  active_applications: number;
  interviews: number;
  offers: number;
  followups_due: number;
  next_action: string;
  /** False when no application source was found. Older snapshots omit this. */
  source_present?: boolean;
}

export interface SlopBlockedRecord {
  id: string;
  source_name: string;
  title: string;
  url_or_path: string;
  signal_score: number;
  reasons: string[];
  blocked_at: string;
}

export interface DashboardPayload {
  status: StatusSummary;
  skill_tree: SkillLevel[];
  concepts: ConceptSummary[];
  quizzes: StoredQuiz[];
  reviews: ReviewItem[];
  hints: ProjectHintRecord[];
  slop_log?: SlopBlockedRecord[];
  projects: ProjectReadinessReport[];
  courses: CourseProgressView[];
  job_hunt?: JobHuntSummary;
  health: SystemSnapshot;
  guard_public: string;
  guard_private: string;
  telemetry: TelemetrySummary;
}
