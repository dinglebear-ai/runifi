"""Derive observed, operation-scoped controller field hints from pinned reference source.

Run against an unpacked sirkirby/unifi-mcp@920cf48 checkout. We inspect
literal model annotations and controller serializers, never import or execute
upstream code. Unknown nested shapes/firmware extensions stay open. This is
not a complete internal API specification.
"""
import ast
import json
import sys
from pathlib import Path

PIN = "sirkirby/unifi-mcp@920cf48"
ROOT = Path(__file__).resolve().parents[1]
SOURCE = (
    "packages/unifi-core/src/unifi_core/network/models"
)
# These model/controller serializer pairs use direct names, except for the
# explicit wire-name remappings recorded below. Paths are inventory templates.
MODELS = {
    "dns": ("DnsRecord", ["/v2/static-dns", "/v2/static-dns/{record_id}"], {}),
    "ap_group": ("ApGroup", ["/v2/apgroups", "/v2/apgroups/{group_id}"], {}),
    "qos": ("QosRule", ["/v2/qos-rules", "/v2/qos-rules/{rule_id}"], {}),
    "oon": ("OonPolicy", ["/v2/object-oriented-network-config", "/v2/object-oriented-network-config/{policy_id}"], {}),
    "nat": ("NatRule", ["/v2/nat", "/v2/nat/{rule_id}"], {}),
    "switch": ("PortProfile", ["/rest/portconf", "/rest/portconf/{profile_id}"], {}),
    "traffic_routes": ("TrafficRoute", ["/v2/trafficroutes", "/v2/trafficroutes/{route_id}"], {"name": "description"}),
    "firewall": ("FirewallRule", ["/v2/firewall-policies", "/v2/firewall-policies/{policy_id}"], {}),
    "networks": ("Network", ["/rest/networkconf", "/rest/networkconf/{config_id}"], {}),
    "wlans": ("Wlan", ["/rest/wlanconf", "/rest/wlanconf/{wlan_id}"], {"network_id": "networkconf_id", "vlan_id": "vlan", "multicast_enhance_enabled": "mcastenhance_enabled"}),
    "dynamic_dns": ("DynamicDns", ["/rest/dynamicdns", "/rest/dynamicdns/{entry_id}"], {}),
}


def shape(annotation: ast.expr) -> dict:
    """Translate only unambiguous annotation types."""
    if isinstance(annotation, ast.Name):
        kind = {"str": "string", "int": "integer", "bool": "boolean", "float": "number", "dict": "object"}.get(annotation.id)
        return {"type": kind} if kind else {}
    if not isinstance(annotation, ast.Subscript) or not isinstance(annotation.value, ast.Name):
        return {}
    generic = annotation.value.id
    if generic == "Optional":
        return shape(annotation.slice)
    if generic in ("List", "list"):
        return {"type": "array", "items": shape(annotation.slice)}
    if generic in ("Dict", "dict"):
        return {"type": "object"}
    if generic == "Literal":
        values = annotation.slice.elts if isinstance(annotation.slice, ast.Tuple) else [annotation.slice]
        if all(isinstance(item, ast.Constant) for item in values):
            return {"enum": [item.value for item in values]}
    return {}


def fields(path: Path, model: str, aliases: dict) -> dict:
    """Project controller-write model annotations, excluding read-only fields."""
    tree = ast.parse(path.read_text())
    cls = next(n for n in tree.body if isinstance(n, ast.ClassDef) and n.name == model)
    serializer = next(n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == "to_controller_create")
    # Accept explicit matched model-field assignments, direct mutable-field
    # serializers, or the traffic/WLAN serializers with explicit aliases.
    literal_fields = set()
    for n in ast.walk(serializer):
        if not isinstance(n, ast.Assign) or not isinstance(n.value, ast.Attribute):
            continue
        for target in n.targets:
            if (
                isinstance(target, ast.Subscript)
                and isinstance(target.slice, ast.Constant)
                and target.slice.value == n.value.attr
            ):
                literal_fields.add(n.value.attr)
    serialized = ast.unparse(serializer)
    direct_mutable = "MUTABLE_FIELDS" in serialized or "to_controller_update(model.model_dump())" in serialized
    direct_all = "all_fields" in serialized and "model_fields.keys()" in serialized
    if not (literal_fields or direct_mutable or direct_all or model == "OonPolicy"):
        raise ValueError(f"No confirmed controller serializer: {path}:{model}")
    result = {}
    for field in cls.body:
        if not isinstance(field, ast.AnnAssign) or not isinstance(field.target, ast.Name):
            continue
        name = field.target.id
        if name in ("id", "_id"):
            continue
        if not (direct_mutable or direct_all or name in literal_fields or (model == "OonPolicy" and name in ("name", "enabled", "target_type", "targets", "secure", "qos", "route"))):
            continue
        parameters = (
            {kw.arg: kw.value for kw in field.value.keywords}
            if isinstance(field.value, ast.Call)
            else {}
        )
        extra = parameters.get("json_schema_extra")
        if extra is not None:
            try:
                if ast.literal_eval(extra).get("mutable") is False:
                    continue
            except (ValueError, TypeError):
                continue
        schema = shape(field.annotation)
        if not schema:
            continue
        for source, dest in (
            ("description", "description"),
            ("ge", "minimum"),
            ("le", "maximum"),
            ("min_length", "minLength"),
            ("max_length", "maxLength"),
        ):
            value = parameters.get(source)
            if isinstance(value, ast.Constant):
                if schema.get("type") == "array":
                    dest = {"minLength": "minItems", "maxLength": "maxItems"}.get(dest, dest)
                schema[dest] = value.value
        result[aliases.get(name, name)] = schema
    return result


if __name__ == "__main__":
    upstream = Path(sys.argv[1])
    inventory = json.loads((ROOT / "data/unifi_internal_endpoint_models.json").read_text())
    known_paths = {row["path"] for row in inventory["tools"]}
    models = {}
    for module, (model, paths, aliases) in MODELS.items():
        for path in paths:
            if path not in known_paths:
                raise ValueError(path)
        source = upstream / SOURCE / f"{module}.py"
        properties = fields(source, model, aliases)
        for path in paths:
            models[path] = {
                "source": f"{PIN}:{SOURCE}/{module}.py#{model}/to_controller_create",
                "properties": properties,
            }
    (ROOT / "data/internal_input_fields.json").write_text(
        json.dumps(models, indent=2, sort_keys=True) + "\n"
    )
