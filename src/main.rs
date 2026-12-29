use astra_plugin_sdk::prelude::*;

#[derive(Default)]
struct SeAssistant;

#[astra::args]
struct DescriptionArgs {
    /// Description of the Space Engineers build (ship, station, rover, etc.)
    description: String,
}

#[astra::args]
struct BuildTypeArgs {
    /// Type of build: ship, station, rover, miner, or general
    build_type: String,
}

#[astra::args]
struct StatusArgs {
    /// Current status of the ongoing build
    current_status: String,
}

#[astra::plugin]
impl SeAssistant {
    /// Check a Space Engineers build description for common errors and issues.
    /// Use when the user describes their ship, station, or rover and asks what might be wrong.
    #[tool]
    async fn check_construction_errors(&self, args: DescriptionArgs) -> Result<String, ToolError> {
        let description = args.description;
        if description.trim().is_empty() {
            return Err(ToolError::BadArguments("Provide a description of the build.".into()));
        }
        let mut issues = Vec::new();
        let lower = description.to_lowercase();
        if !lower.contains("thruster") && (lower.contains("ship") || lower.contains("rover")) {
            issues.push("- Missing thrusters: ships and rovers need thrust in all directions for control.");
        }
        if lower.contains("oxygen") && !lower.contains("vent") && !lower.contains("airtight") {
            issues.push("- Possible airtightness issues: check for leaks if oxygen is depleting.");
        }
        if !lower.contains("power") && !lower.contains("battery") && !lower.contains("reactor") {
            issues.push("- Power system not mentioned: ensure batteries, reactors, or solar are present and connected.");
        }
        if lower.contains("conveyor") && !lower.contains("sorter") {
            issues.push("- Conveyor network may need sorters or proper connections for inventory management.");
        }
        if issues.is_empty() {
            Ok("No obvious issues detected from the description. Provide more details (thrusters, power, airtight status, purpose) for better analysis.".into())
        } else {
            Ok(format!("Potential issues found:\n{}\n\nRecommend checking power grid, thruster placement, and airtightness in-game.", issues.join("\n")))
        }
    }

    /// Get construction tips for a specific type of Space Engineers build.
    /// Use for guidance on ships, stations, rovers, etc.
    #[tool]
    async fn get_building_tips(&self, args: BuildTypeArgs) -> Result<String, ToolError> {
        let tips = match args.build_type.to_lowercase().as_str() {
            "ship" | "spaceship" => "Tips for ships:\n- Balance thrusters in all 6 directions.\n- Place gyros near center of mass.\n- Use large grid for bigger ships, small for fighters.\n- Ensure airtight for oxygen if needed.\n- Test in creative mode first.",
            "station" | "base" => "Tips for stations:\n- Use solar or wind for power in atmosphere, reactors in space.\n- Plan conveyor networks early.\n- Make it airtight for living quarters.\n- Add docking ports and connectors.\n- Consider defense with turrets.",
            "rover" => "Tips for rovers:\n- Low center of gravity.\n- Wheel suspension tuned for terrain.\n- Power with batteries + solar/wind.\n- Thrusters for emergency lift if on planet.\n- Inventory for mining.",
            "miner" => "Tips for miners:\n- Drill placement and conveyor to containers.\n- Sufficient cargo space.\n- Power for drills and thrusters.\n- Remote control or autopilot if possible.\n- Safety for collisions.",
            _ => "General tips:\n- Always start in creative to prototype.\n- Check power and conveyors often.\n- Use projectors for blueprints.\n- Test systems separately.\n- Refer to in-game help or wiki for block specifics.",
        };
        Ok(tips.to_string())
    }

    /// Suggest next steps or common checks for an ongoing Space Engineers construction.
    /// Use when the user is mid-build and needs guidance.
    #[tool]
    async fn suggest_next_step(&self, args: StatusArgs) -> Result<String, ToolError> {
        let current_status = args.current_status;
        if current_status.trim().is_empty() {
            return Ok("Describe the current status of your build (e.g., 'hull done, no power yet') for specific suggestions.".into());
        }
        Ok(format!("Based on status '{}':\n- Verify all blocks are connected via conveyors if needed.\n- Test power by activating systems.\n- Check for red error messages in control panels.\n- Add redundant systems for critical parts.\n- Save a blueprint frequently.\nFor in-game following and real-time help, a separate Space Engineers mod/integration would be required; this plugin provides AI tools for advice.", current_status))
    }
}

astra::main!(SeAssistant::default());

#[cfg(test)]
mod tests {
    use super::*;
    use astra_plugin_sdk::testing::Harness;

    #[tokio::test]
    async fn it_starts_and_answers() {
        let h = Harness::new(SeAssistant::default())
            .with_config(json!({}))
            .start()
            .await
            .expect("the plugin started");

        let tools = h.tools().await;
        assert!(tools.iter().any(|t| t.name == "check_construction_errors"));
        assert!(tools.iter().any(|t| t.name == "get_building_tips"));
        assert!(tools.iter().any(|t| t.name == "suggest_next_step"));

        let answer = h.call_tool("get_building_tips", json!({"build_type": "ship"})).await.expect("answered");
        assert!(answer.contains("Tips for ships"));

        assert!(h.health().await.0);
    }
}
