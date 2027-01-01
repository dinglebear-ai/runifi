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
    ) if k in schema}
    if "items" in schema:
        out["items"] = shape(schema["items"], seen)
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
    return out or {"type": "string"}


def inputs(operation):
    props = {}
    required = []
    query = {"type": "object", "properties": {}}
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
    for row in inventory["operations"]:
        if row["operation_id"].startswith("Connector"):
            continue  # The five connector tools are separate from Network OpenAPI.
        op = spec["paths"][row["path"]][row["method"].lower()]
        if op["operationId"] != row["operation_id"]:
            raise ValueError(row["operation_id"])
        schemas[row["method"] + " " + row["path"]] = inputs(op)
    (root / "data/network_inputs.json").write_text("{\n" + ",\n".join(
        "  " + json.dumps(k) + ": " + json.dumps(v, separators=(",", ":"))
        for k, v in schemas.items()
    ) + "\n}\n")
