"""Shared HTTP calls for MathCAT's issue and PR workflows."""

import json
import os
import urllib.request

API = "https://api.github.com"
MODELS_API = "https://api.openai.com/v1/chat/completions"


def github(method: str, path: str, body: dict | None = None):
    """Call the GitHub API and return the decoded JSON answer."""
    request = urllib.request.Request(
        API + path,
        method=method,
        data=None if body is None else json.dumps(body).encode(),
        headers={
            "Authorization": f"Bearer {os.environ['GITHUB_TOKEN']}",
            "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28",
        },
    )
    with urllib.request.urlopen(request, timeout=120) as response:
        return json.load(response)


def model_answer(model: str, prompt: str, text: str) -> str:
    """Return the raw answer. Each caller validates its own JSON format."""
    request = urllib.request.Request(
        MODELS_API,
        method="POST",
        data=json.dumps(
            {
                "model": model,
                "response_format": {"type": "json_object"},
                "messages": [
                    {"role": "system", "content": prompt},
                    {"role": "user", "content": text},
                ],
            }
        ).encode(),
        headers={
            "Authorization": f"Bearer {os.environ['OPENAI_API_KEY']}",
            "Content-Type": "application/json",
        },
    )
    with urllib.request.urlopen(request, timeout=120) as response:
        return json.load(response)["choices"][0]["message"]["content"]
