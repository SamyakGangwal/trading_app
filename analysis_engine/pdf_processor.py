import fitz  # PyMuPDF

def extract_text_from_pdf(pdf_path):
    """
    Reads a PDF file and returns the full text content.
    """
    try:
        doc = fitz.open(pdf_path)
        text = ""
        # We only read the first 10 pages to save time/context window. 
        # Most alpha is in the Abstract, Intro, and Conclusion.
        for page_num in range(min(10, len(doc))):
            page = doc.load_page(page_num)
            text += page.get_text()
        return text
    except Exception as e:
        print(f"❌ Error reading PDF {pdf_path}: {e}")
        return None