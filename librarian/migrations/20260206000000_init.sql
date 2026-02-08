-- 1. Papers Table (Metadata)
CREATE TABLE IF NOT EXISTS papers (
    id VARCHAR(255) PRIMARY KEY,
    title TEXT NOT NULL,
    summary TEXT,
    published_date DATE,
    pdf_url TEXT,
    primary_category VARCHAR(255),
    downloaded BOOLEAN DEFAULT FALSE,
    processed_by_ai BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 2. Constraints Table (For STEM OPT Safety)
CREATE TABLE IF NOT EXISTS trade_constraints (
    month_key VARCHAR(7) PRIMARY KEY, -- "2026-02"
    trades_executed INT DEFAULT 0,
    max_trades_allowed INT DEFAULT 10
);

-- 3. Hallucinations Log (For AI Punishment)
CREATE TABLE IF NOT EXISTS ai_hallucinations (
    id SERIAL PRIMARY KEY,
    paper_id VARCHAR(255) REFERENCES papers(id),
    hallucination_text TEXT NOT NULL,
    correction_text TEXT NOT NULL,
    severity_score INT DEFAULT 1,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);