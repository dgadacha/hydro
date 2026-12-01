import Foundation

/// How a property value is drawn in the inspector.
public enum PropertyValue: Equatable, Sendable {
    case text(String)
    case vector([Double])
    /// sRGB components from 0 to 1, with or without alpha.
    case color([Double])
}

public struct PropertyLine: Equatable, Identifiable, Sendable {
    public let label: String
    public let value: PropertyValue
    public var id: String { label }
}

/// Turns the raw data of a component into inspector rows. Known components
/// get proper labels and units; unknown ones are shown field by field, so
/// that nothing stored in the scene is hidden.
public enum ComponentPresentation {
    public static func title(_ component: String) -> String {
        humanize(component)
    }

    public static func systemImage(_ component: String) -> String {
        switch component {
        case "Transform": "move.3d"
        case "MeshRenderer": "cube"
        case "Camera": "video"
        case "DirectionalLight": "sun.max"
        case "Collider": "square.dashed"
        case "RigidBody": "scalemass"
        case "Health": "heart"
        case "CharacterMotor": "figure.walk"
        case "FirstPersonController": "figure.run"
        case "ThirdPersonCamera": "camera.viewfinder"
        case "TopDownCamera": "arrow.down.to.line"
        case "AimController": "scope"
        case "Score": "number.circle"
        case "Collectible": "star.circle"
        case "Timer": "timer"
        case "DeathAction": "xmark.circle"
        case "Interactable": "hand.tap"
        case "Mover": "arrow.up.and.down.square"
        case "UIText": "textformat"
        case "Crosshair": "plus.viewfinder"
        case "GameFlow": "flag.checkered"
        case "FollowTarget": "figure.walk.motion"
        case "Weapon": "target"
        case "ContactDamage": "flame"
        case "PlayerInput": "keyboard"
        case "FirstPersonCamera": "eye"
        case "KillZone": "xmark.octagon"
        case "Checkpoint": "flag"
        default: "puzzlepiece.extension"
        }
    }

    /// Rows for every component except Transform, which has its own layout.
    public static func lines(component: String, value: JSONValue) -> [PropertyLine] {
        guard case .object(let fields) = value else {
            return [PropertyLine(label: "Value", value: .text(value.display))]
        }
        var lines: [PropertyLine] = []
        for key in fields.keys.sorted() {
            guard let field = fields[key] else { continue }
            switch (component, key, field) {
            case ("Camera", "fovY", .number(let radians)):
                lines.append(line("Field of View", .text(JSONValue.format(radians * 180 / .pi) + "°")))
            case ("Camera", "near", .number(let meters)), ("Camera", "far", .number(let meters)):
                lines.append(line(humanize(key), .text(JSONValue.format(meters) + " m")))
            case ("DirectionalLight", "illuminance", .number(let lux)):
                lines.append(line("Illuminance", .text(JSONValue.format(lux) + " lx")))
            case ("MeshRenderer", "mesh", .object(let source)):
                if case .string(let primitive)? = source["primitive"] {
                    lines.append(line("Mesh", .text(humanize(primitive))))
                } else if case .string(let model)? = source["model"] {
                    lines.append(line("Model", .text(model)))
                } else {
                    lines.append(line("Mesh", .text(field.display)))
                }
            case ("Collider", "shape", .object(let shape)):
                // {"box": {"size": [...]}}: one key names the shape.
                if shape.count == 1, let (name, parameters) = shape.first, case .object(let values) = parameters {
                    lines.append(line("Shape", .text(humanize(name))))
                    for parameter in values.keys.sorted() {
                        if let value = values[parameter] { lines.append(line(humanize(parameter), generic(parameter, value))) }
                    }
                } else {
                    lines.append(line("Shape", .text(field.display)))
                }
            case ("RigidBody", "type", .string(let kind)):
                lines.append(line("Body Type", .text(humanize(kind))))
            default:
                lines.append(line(humanize(key), generic(key, field)))
            }
        }
        return lines
    }

    private static func line(_ label: String, _ value: PropertyValue) -> PropertyLine {
        PropertyLine(label: label, value: value)
    }

    private static func generic(_ key: String, _ value: JSONValue) -> PropertyValue {
        if let numbers = value.numbers {
            if key.lowercased().hasSuffix("color"), (3...4).contains(numbers.count) { return .color(numbers) }
            if numbers.count == 3 { return .vector(numbers) }
        }
        if case .string(let text) = value { return .text(text) }
        return .text(value.display)
    }

    /// "fovY" → "Fov Y", "rigid_body" → "Rigid Body", "MeshRenderer" → "Mesh Renderer".
    public static func humanize(_ identifier: String) -> String {
        var words: [String] = []
        var current = ""
        for character in identifier {
            if character == "_" || character == "-" || character == " " {
                if !current.isEmpty { words.append(current) }
                current = ""
            } else if character.isUppercase, let last = current.last, !last.isUppercase {
                words.append(current)
                current = String(character)
            } else {
                current.append(character)
            }
        }
        if !current.isEmpty { words.append(current) }
        return words.map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined(separator: " ")
    }
}
