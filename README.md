# TinyFish MCP Server for Zed

A Zed extension that connects Zed's Agent Panel to TinyFish's hosted MCP server (`https://agent.tinyfish.ai/mcp`) through `mcp-remote`, giving your agent web search, page fetching and web agents.

## Install

Open Zed's Extensions view (`zed: extensions`), search for **TinyFish**, and click Install.

## Tools

| Tool | Description |
| --- | --- |
| `search` | Search the live web, news and research papers, with domain, date, recency, country and language filters |
| `fetch_content` | Read up to 10 URLs, including JavaScript-rendered pages, as clean Markdown, HTML or JSON |
| `run_web_automation` | Run a web agent on a site with a goal in plain language |
| `run_deep_research_async` | Start a cited research report |

The server also has tools for browser sessions, monitors and datasets. See the [MCP tools reference](https://docs.tinyfish.ai/mcp-integration).

## Authentication

The API key is optional. Without one, the first start opens your browser to sign in to TinyFish (OAuth), and the sign-in is kept for later sessions.

To use a key instead, create one at [agent.tinyfish.ai/api-keys](https://agent.tinyfish.ai/api-keys) and add it to `settings.json`:

```json
{
  "context_servers": {
    "mcp-server-tinyfish": {
      "settings": {
        "tinyfish_api_key": "sk-tinyfish-..."
      }
    }
  }
}
```

The key is sent in the `X-API-Key` header. It is passed to `mcp-remote` through an environment variable, so it does not appear in the process list.

Search and Fetch are free within a daily allowance. Web agent runs, research, monitors and datasets are billed to your TinyFish account.

## Without the extension

Zed supports remote MCP servers with OAuth directly, so you can also add this to `settings.json`:

```json
{
  "context_servers": {
    "tinyfish": {
      "url": "https://agent.tinyfish.ai/mcp"
    }
  }
}
```

## License

MIT
