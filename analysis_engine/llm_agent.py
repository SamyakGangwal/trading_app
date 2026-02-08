import ollama
import json

class ResearchAgent:
    def __init__(self, model="llama3"):
        self.model = model

    def analyze_paper(self, text, hallucination_constraints=[]):
        """
        Sends paper text to LLM and asks for structured JSON output.
        Returns: (analysis_dict, error_message) tuple
        """
        
        # 1. Build the "Punishment" Context
        # If the AI messed up before, we remind it here.
        constraints_str = ""
        if hallucination_constraints:
            constraints_str = "CRITICAL INSTRUCTIONS (PREVIOUS FAILURES):\n"
            for h in hallucination_constraints:
                constraints_str += f"- DO NOT claim: {h['hallucination_text']}. {h['correction_text']}\n"

        # 2. Construct the Prompt
        system_prompt = f"""
        You are a Quantitative Researcher for a Hedge Fund. 
        Your job is to read academic papers and extract "Alpha Signals" for long-term investment.
        
        {constraints_str}

        CRITICAL: You MUST respond with ONLY a valid JSON object. No explanations, no markdown, no extra text.
        
        Required JSON structure:
        {{
            "summary": "2 sentence summary of the hypothesis.",
            "asset_class": "Stocks, Bonds, Crypto, or Macro?",
            "sentiment": "Bullish, Bearish, or Neutral?",
            "trading_signal": "Describe the specific strategy (e.g., 'Long low-volatility stocks').",
            "confidence_score": 0.7,
            "relevance_to_retail": "High or Low? (Can a retail trader execute this?)"
        }}
        
        Respond with ONLY the JSON object.
        """

        # 3. Call Ollama with JSON format specification
        try:
            response = ollama.chat(
                model=self.model, 
                messages=[
                    {'role': 'system', 'content': system_prompt},
                    {'role': 'user', 'content': f"Analyze this text:\n\n{text[:15000]}"} # Limit context
                ],
                format='json',  # Request JSON format from Ollama
                options={
                    'temperature': 0.3,  # Lower temperature for more consistent output
                }
            )
            
            
            # 4. Clean and Parse JSON  
            # The response is a ChatResponse object, not a dict
            if hasattr(response, 'message') and hasattr(response.message, 'content'):
                content = response.message.content
            elif isinstance(response, dict) and 'message' in response:
                content = response['message']['content']
            else:
                error_msg = f"Unexpected response format: {type(response)}"
                print(f"⚠️ {error_msg}")
                return (None, error_msg)
            
            # Check if response is empty
            if not content or not content.strip():
                error_msg = "LLM returned empty response"
                print(f"⚠️ {error_msg}")
                return (None, error_msg)
            
            # Find the JSON object in the response (sometimes models chat around it)
            start = content.find('{')
            end = content.rfind('}') + 1
            
            if start == -1 or end == 0:
                error_msg = "No JSON found in LLM response"
                snippet = content[:200]
                print(f"⚠️ {error_msg}. Response snippet: {snippet}")
                return (None, f"{error_msg} | Response: {snippet}")
                
            json_str = content[start:end]
            
            # Validate we have something to parse
            if not json_str or json_str == '{}':
                error_msg = "Empty JSON extracted from response"
                print(f"⚠️ {error_msg}")
                return (None, error_msg)
            
            return (json.loads(json_str), None)
            
        except json.JSONDecodeError as e:
            error_msg = f"JSON Parse Error: {e}"
            print(f"⚠️ {error_msg}")
            snippet = content[:200] if 'content' in locals() else 'N/A'
            print(f"   Response snippet: {snippet}")
            return (None, f"{error_msg} | Response: {snippet}")
        except Exception as e:
            error_msg = f"LLM Error: {e}"
            print(f"⚠️ {error_msg}")
            return (None, error_msg)