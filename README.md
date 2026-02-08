# Trading App - Academic Research for Long-Term Investment

A automated research system that harvests quantitative finance papers from arXiv, analyzes them using AI, and extracts actionable investment signals for long-term portfolio strategies.

## 🎯 Project Goal

Transform academic research into practical, long-term investment insights by:
- Automatically discovering high-quality quantitative finance research
- Using AI to extract "alpha signals" from academic papers
- Building a knowledge base for evidence-based, long-term investment decisions
- Filtering out low-impact research through automated curation

## 🏗️ Architecture

### Librarian (Rust)
Harvests papers from arXiv using OAI-PMH protocol with built-in quality curation:
- Downloads PDFs from q-fin category
- Filters papers by citation count and recency
- Handles old-style and new-style arXiv identifiers
- Stores metadata in PostgreSQL

### Analysis Engine (Python)
Processes papers using local LLM (Llama 3):
- Extracts text from PDFs
- Analyzes papers for trading signals and sentiment
- Identifies asset classes and confidence levels
- Tracks AI hallucinations for iterative improvement

### Database (PostgreSQL)
Central storage for papers, analysis results, and quality metrics.

## 📋 Prerequisites

### System Requirements
- **OS**: Linux (tested on Ubuntu/Debian)
- **RAM**: 16GB+ (for running Llama 3)
- **Storage**: 20GB+ for papers and models

### Software Dependencies

#### Rust Toolchain
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

#### Python 3.8+
```bash
sudo apt-get install python3 python3-pip python3-venv
```

#### PostgreSQL 14+
```bash
sudo apt-get install postgresql postgresql-contrib
```

#### Ollama (for Llama 3)
```bash
curl -fsSL https://ollama.com/install.sh | sh
ollama pull llama3
```

## 🚀 Setup

### 1. Database Setup
```bash
sudo -u postgres psql
CREATE DATABASE trade_app;
CREATE USER postgres WITH PASSWORD 'your_password';
GRANT ALL PRIVILEGES ON DATABASE trade_app TO postgres;
\q
```

### 2. Configure Environment
```bash
# Librarian
cd librarian
cp dev.env .env
# Edit .env with your database credentials

# Analysis Engine
cd ../analysis_engine
cp dev.env .env
# Edit .env with your database credentials
```

### 3. Install Dependencies

**Librarian (Rust)**
```bash
cd librarian
cargo build --release
```

**Analysis Engine (Python)**
```bash
cd analysis_engine
pip3 install -r requirements.txt
```

### 4. Run the System

**Start the Librarian** (harvests papers)
```bash
cd librarian
cargo run
```

**Start the Analysis Engine** (processes papers)
```bash
cd analysis_engine
python3 main.py
```

## 📁 Project Structure

```
trading_app/
├── librarian/          # Rust: Paper harvesting and curation
│   ├── src/
│   │   ├── main.rs
│   │   ├── services.rs  # OAI-PMH harvesting
│   │   ├── curator.rs   # Quality filtering
│   │   └── db.rs        # Database operations
│   └── data/pdfs/       # Downloaded papers
│
├── analysis_engine/     # Python: AI-powered analysis
│   ├── main.py
│   ├── llm_agent.py     # LLM integration
│   ├── pdf_processor.py # Text extraction
│   └── db.py            # Database operations
│
└── README.md
```

## 🔧 Configuration

### Librarian Settings (dev.env)
- `DATABASE_URL`: PostgreSQL connection string
- `DOWNLOAD_DIR`: Path to store PDFs

### Analysis Engine Settings (dev.env)
- `DATABASE_URL`: PostgreSQL connection string
- `PDF_DIR`: Path to read PDFs

## 🎓 How It Works

1. **Harvesting**: Librarian queries arXiv's OAI-PMH API for q-fin papers
2. **Curation**: Filters papers by citation count and metadata quality
3. **Download**: Fetches PDFs (or HTML) for approved papers
4. **Extraction**: Reads PDF content and extracts text
5. **Analysis**: Llama 3 analyzes papers for investment insights
6. **Storage**: Results saved to database for future reference

## 🛠️ Maintenance

### Database Backup
```bash
cd librarian/src
python3 backup_db.py
```

### Database Restore
```bash
cd librarian/src
python3 restore_db.py backup_YYYYMMDD_HHMMSS.sql
```

## 📝 License

This project is licensed under the GNU Affero General Public License v3.0 - see the [LICENSE](LICENSE) file for details.

## ⚠️ Disclaimer

This software is for educational and research purposes only. It is not financial advice. Always conduct your own research and consult with qualified financial advisors before making investment decisions.

## 🤝 Contributing

This is a research project. Feel free to fork and adapt for your own use cases.
