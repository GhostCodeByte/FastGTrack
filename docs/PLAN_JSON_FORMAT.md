# FastGTrack Training Plan JSON

FastGTrack imports training plans from local JSON files. The app does not call ChatGPT or any cloud service. You can ask an agent to generate JSON that follows this format, save it as a `.json` file, and place it in the app import folder.

## Import behavior

- Schema version: `1`
- Import mode: additive
- Existing workout history is not deleted
- Existing exercises are matched by name, case-insensitively
- Unknown exercises are created as local custom exercises
- Mixed `set_type` or `weight_type` values inside one exercise are rejected

On Android, place generated plan JSON files in the app-specific external import folder:

```text
/sdcard/Android/data/com.fastgtrack.app/files/FastGTrack/imports/
```

For emulator testing:

```bash
adb shell mkdir -p /sdcard/Android/data/com.fastgtrack.app/files/FastGTrack/imports
adb push my-plan.json /sdcard/Android/data/com.fastgtrack.app/files/FastGTrack/imports/
```

## Example

```json
{
  "schema_version": 1,
  "app": "FastGTrack",
  "exported_at": "2026-06-19 12:00",
  "plans": [
    {
      "name": "Push Day Hypertrophy",
      "icon": "Bench",
      "assigned_days": ["Monday", "Thursday"],
      "exercises": [
        {
          "name": "Bench Press",
          "muscle_group": "Chest",
          "equipment": "Barbell",
          "description": "Barbell bench press.",
          "set_type": "Normal",
          "weight_type": "Kg",
          "sets": [
            { "reps": 8, "weight": 80, "rest_seconds": 120 },
            { "reps": 8, "weight": 80, "rest_seconds": 120 },
            { "reps": 10, "weight": 72.5, "rest_seconds": 90 }
          ]
        }
      ]
    }
  ]
}
```

## Fields

`schema_version`: required integer, currently `1`.

`app`: optional descriptive string. Use `FastGTrack`.

`exported_at`: optional local timestamp string.

`plans`: required array. Each import can include up to 50 plans.

Plan fields:

- `name`: required, 1 to 80 characters
- `icon`: optional; accepted values are `Bench`, `HandStand`, `leg`, `Run`
- `assigned_days`: optional array of weekday names or short names
- `exercises`: required array, 1 to 80 exercises per plan

Exercise fields:

- `name`: required, 1 to 100 characters
- `muscle_group`: optional; examples: `Chest`, `Upper Back`, `Legs`, `Cardio`
- `equipment`: optional; examples: `Barbell`, `Dumbbell`, `Machine`, `Cable`, `Bodyweight`
- `description`: optional, up to 1200 characters
- `set_type`: optional; `Normal`, `To Failure`, `Timed`, `Dropset`, `Warmup`
- `weight_type`: optional; `Kg`, `Lbs`, `Bodyweight`, `Assisted`, `BW+`
- `sets`: required array, 1 to 20 sets per exercise

Set fields:

- `reps`: optional integer, 1 to 1000
- `duration_seconds`: optional integer, 1 to 86400
- `weight`: optional number, 0 to 2000
- `rest_seconds`: optional integer, 0 to 7200
- `set_type`: optional, must match the parent exercise if present
- `weight_type`: optional, must match the parent exercise if present

## Prompt for an agent

```text
Create a FastGTrack training plan JSON file using schema_version 1.
Return only valid JSON. Use Kg. Use known exercise names when possible.
Create one plan with 4 training days, 5 exercises per day, and 3 sets per exercise.
Follow the documented fields and validation limits.
```
