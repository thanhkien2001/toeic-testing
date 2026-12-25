export interface AuthUser {
    id: number;
    name: string;
    email: string;
    role: 'user' | 'reviewer' | 'admin';
    target_score: number;
}

export interface SharedPageProps {
    [key: string]: unknown;
    name: string;
    appUrl: string;
    status?: string | null;
    analytics?: {
        ga4_id: string | null;
        clarity_id: string | null;
    };
    adminMeta?: {
        open_reports_count: number;
    };
    auth: {
        user: AuthUser | null;
        is_guest: boolean;
    };
}

export interface TocItem {
    id: string;
    text: string;
    level: number;
}

export interface SeoPostCard {
    id: number;
    title: string;
    slug: string;
    category: string;
    category_label: string;
    excerpt: string | null;
    cover_image_url: string | null;
    reading_minutes: number;
    view_count: number;
    author_name: string;
    published_date: string;
}

export interface ToeicTest {
    id: number;
    title: string;
    slug: string;
    status: 'draft' | 'generating' | 'reviewing' | 'published' | 'archived';
    source: string;
    category: string;
    difficulty: 'easy' | 'standard' | 'hard';
    tags: string[] | null;
    meta_title: string | null;
    meta_description: string | null;
    summary: string | null;
    thumbnail_url: string | null;
    full_audio_url: string | null;
    full_audio_duration_ms: number | null;
    duration_minutes: number;
    total_questions: number;
    attempt_count: number;
    published_at: string | null;
    created_at: string;
}

export interface PassageItem {
    type: 'html' | 'table' | 'image';
    doc_type?: string | null;
    title?: string | null;
    content: string;
}

export interface ExamGroupDto {
    id: number;
    part: number;
    order_index: number;
    audio_url: string | null;
    audio_start_ms: number | null;
    audio_end_ms: number | null;
    speaker_count: number | null;
    has_graphic: boolean;
    passages: PassageItem[];
}

export interface ReviewGroupDto extends ExamGroupDto {
    transcript: string | null;
}

export interface ExamQuestionDto {
    id: number;
    group_id: number | null;
    part: number;
    question_number: number;
    content: string | null;
    options: Record<string, string>;
    audio_url: string | null;
    audio_start_ms: number | null;
    audio_end_ms: number | null;
    image_url: string | null;
}

export interface ReviewQuestionDto extends ExamQuestionDto {
    correct_option: string;
    transcript: string | null;
    explanation: string | null;
    skill_tags: string[];
}

export interface SavedAnswerState {
    selected_option: 'A' | 'B' | 'C' | 'D' | null;
    is_flagged: boolean;
}

export interface ReviewAnswerState extends SavedAnswerState {
    is_correct: boolean;
}

export interface PartBreakdownItem {
    part: number;
    correct: number;
    total: number;
    answered: number;
    accuracy_percent: number;
}

export interface SkillWeakness {
    tag: string;
    correct: number;
    total: number;
    accuracy_percent: number;
}

export interface AttemptRecord {
    id: number;
    test_id: number;
    mode: 'full' | 'practice';
    selected_parts: number[];
    status: 'in_progress' | 'completed' | 'expired';
    time_limit_seconds: number | null;
    started_at: string;
    expires_at: string | null;
    submitted_at: string | null;
    time_spent_seconds: number;
    total_questions_assigned: number;
    answered_count: number;
    listening_correct: number | null;
    reading_correct: number | null;
    listening_score: number | null;
    reading_score: number | null;
    total_score: number | null;
    accuracy_percent: string | number | null;
    part_breakdown: PartBreakdownItem[] | null;
    test?: ToeicTest;
}

export interface ValidationReport {
    is_valid: boolean;
    errors: string[];
    warnings: string[];
}

export interface AiGenerationRun {
    id: number;
    test_id: number;
    workflow_id: string | null;
    status: 'queued' | 'running' | 'needs_review' | 'completed' | 'failed';
    config: Record<string, unknown>;
    total_cost_usd: string | number;
    error_message: string | null;
    started_at: string | null;
    finished_at: string | null;
    created_at: string;
}

export interface AiGenerationStep {
    id: number;
    run_id: number;
    step_key: string;
    status: 'pending' | 'running' | 'succeeded' | 'failed';
    attempt_count: number;
    provider: string | null;
    input_tokens: number;
    output_tokens: number;
    tts_characters: number;
    cost_usd: string | number;
    error_message: string | null;
}
