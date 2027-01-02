"""Create offline MCP parameter metadata from the pinned UniFi Network OpenAPI."""
import json
from pathlib import Path
from urllib.request import urlopen

root = Path(__file__).resolve().parents[1]
version = "v11.1.69"
url = f"https://developer.ui.com/network/{version}/openapi.json"


def shape(schema, seen=()):
    if "$ref" in schema:
        key = schema["$ref"].removeprefix("#/components/schemas/")
        if key in seen:
            return {"type": "object"}
        return shape(spec["components"]["schemas"][key], (*seen, key))
    out = {k: schema[k] for k in (
        "type", "format", "enum", "minimum", "maximum", "minLength", "maxLength",
        "minItems", "maxItems", "required", "default", "pattern", "const",
        "writeOnly", "readOnly",
    ) if k in schema}
    if "items" in schema:
        out["items"] = shape(schema["items"], seen)
    if "additionalProperties" in schema:
        extra = schema["additionalProperties"]
        out["additionalProperties"] = shape(extra, seen) if isinstance(extra, dict) else extra
    for key in ("oneOf", "anyOf", "allOf"):
        if key in schema:
            out[key] = [shape(s, seen) for s in schema[key]]
    if "properties" in schema:
        out.setdefault("type", "object")
        out["properties"] = {k: shape(v, seen) for k, v in schema["properties"].items()}
    disc = schema.get("discriminator", {})
    if disc.get("mapping"):
        name = disc["propertyName"]
        out.setdefault("properties", {})[name] = {"type": "string", "enum": list(disc["mapping"])}
        out["oneOf"] = []
        for tag, ref in disc["mapping"].items():
            variant = shape({"$ref": ref}, seen)
            variant.setdefault("properties", {})[name] = {"const": tag}
            out["oneOf"].append(variant)
    return out


def compact_output(schema, depth=0):
    """Keep discovery payload bounded while retaining documented result fields."""
    keys = ("type", "format", "enum", "required")
    compact = {k: schema[k] for k in keys if k in schema}
    if depth >= 3:
        return {k: compact[k] for k in ("type", "format") if k in compact}
    if "properties" in schema:
        compact["properties"] = {
            key: compact_output(value, depth + 1)
            for key, value in schema["properties"].items()
        }
    if "items" in schema:
        compact["items"] = compact_output(schema["items"], depth + 1)
    for key in ("oneOf", "anyOf", "allOf"):
        if key in schema:
            compact[key] = [compact_output(value, depth + 1) for value in schema[key]]
    return compact


def inputs(operation):
    props = {}
    required = []
    query = {
        "type": "object",
        "properties": {},
        "additionalProperties": {"type": ["string", "number", "boolean", "null"]},
    }
    for param in operation.get("parameters", []):
        name = param["name"]
        if param["in"] == "path":
            props[name] = shape(param["schema"])
            if name != "siteId":
                required.append(name)
        if param["in"] == "query":
            query["properties"][name] = shape(param["schema"])
            if param.get("required"):
                query.setdefault("required", []).append(name)
    query["description"] = (
        "Documented query parameters in the pinned UniFi Network API; scalar firmware extensions remain accepted."
        if query["properties"]
        else "No query parameters are documented for this operation. Omit query unless using a known scalar firmware extension."
    )
    if operation.get("operationId") == "getFirewallPolicyOrdering":
        # Rust normalizes this existing compatibility alias to both zone IDs.
        query["properties"]["firewallZoneId"] = {
            "type": "string",
            "format": "uuid",
            "description": "Compatibility alias supplying both source and destination zone IDs.",
        }
        ids = query.pop("required", ["sourceFirewallZoneId", "destinationFirewallZoneId"])
        query["anyOf"] = [{"required": ids}, {"required": ["firewallZoneId"]}]
        required.append("query")
    props["query"] = query
    if "required" in query:
        required.append("query")
    if body := operation.get("requestBody"):
        props["body"] = shape(body["content"]["application/json"]["schema"])
        if body.get("required"):
            required.append("body")
    result = {"type": "object", "properties": props, "additionalProperties": False}
    if required:
        result["required"] = required
    return result


if __name__ == "__main__":
    with urlopen(url, timeout=30) as response:
        spec = json.load(response)
    inventory = json.loads((root / "data/unifi_official_network_v11_1_69.json").read_text())
    schemas = {}
    outputs = {}
    for row in inventory["operations"]:
        if row["operation_id"].startswith("Connector"):
            continue  # The five connector tools are separate from Network OpenAPI.
        op = spec["paths"][row["path"]][row["method"].lower()]
        if op["operationId"] != row["operation_id"]:
            raise ValueError(row["operation_id"])
        key = row["method"] + " " + row["path"]
        schemas[key] = inputs(op)
        responses = []
        for status, response in op.get("responses", {}).items():
            if str(status).startswith("2"):
                content = response.get("content", {}).get("application/json", {})
                if response_schema := content.get("schema"):
                    responses.append(compact_output(shape(response_schema)))
        if responses:
            outputs[key] = responses[0] if len(responses) == 1 else {"anyOf": responses}
    (root / "data/network_inputs.json").write_text("{\n" + ",\n".join(
        "  " + json.dumps(k) + ": " + json.dumps(v, separators=(",", ":"))
        for k, v in schemas.items()
    ) + "\n}\n")

    (root / "data/network_outputs.json").write_text("{\n" + ",\n".join(
        "  " + json.dumps(k) + ": " + json.dumps(v, separators=(",", ":"))
        for k, v in outputs.items()
    ) + "\n}\n")
