//! Generates the actual Xcode / Swift project folder and file structure on disk.

use std::fs;
use std::path::{Path, PathBuf};

pub struct NewProjectConfig {
    pub name: String,
    pub organization_id: String,
    #[allow(dead_code)]
    pub language: String,
    #[allow(dead_code)]
    pub interface: String,
    pub storage: String,
    pub include_tests: bool,
}

pub fn create_project_on_disk(parent_dir: &Path, config: &NewProjectConfig) -> std::io::Result<PathBuf> {
    let project_root = parent_dir.join(&config.name);
    fs::create_dir_all(&project_root)?;

    let app_bundle_id = format!("{}.{}", config.organization_id.trim(), config.name.trim());

    // 1. Project container (e.g. MiApp.xcodeproj)
    let xcodeproj_dir = project_root.join(format!("{}.xcodeproj", config.name));
    let xcshareddata = xcodeproj_dir.join("xcshareddata");
    let xcuserdata = xcodeproj_dir.join("xcuserdata");
    fs::create_dir_all(&xcshareddata)?;
    fs::create_dir_all(&xcuserdata)?;

    let pbxproj_content = format!(
        r#"// !$*UTF8*$!
{{
	archiveVersion = 1;
	classes = {{
	}};
	objectVersion = 77;
	objects = {{
		/* Project: {name} */
		/* Target: {name} */
		/* Bundle Identifier: {bundle_id} */
	}};
	rootObject = 010000000000000000000001 /* Project object */;
}}
"#,
        name = config.name,
        bundle_id = app_bundle_id
    );
    fs::write(xcodeproj_dir.join("project.pbxproj"), pbxproj_content)?;

    // 2. Main source folder (e.g. MiApp/)
    let app_source_dir = project_root.join(&config.name);
    fs::create_dir_all(&app_source_dir)?;

    let is_swift_data = config.storage == "SwiftData";

    // 2a. App entry file (e.g. MiAppApp.swift)
    let app_swift_content = if is_swift_data {
        format!(
            r#"//
//  {name}App.swift
//  {name}
//
//  Created by Ncode.
//

import SwiftUI
import SwiftData

@main
struct {name}App: App {{
    var sharedModelContainer: ModelContainer = {{
        let schema = Schema([
            Item.self,
        ])
        let modelConfiguration = ModelConfiguration(schema: schema, isStoredInMemoryOnly: false)

        do {{
            return try ModelContainer(for: schema, configurations: [modelConfiguration])
        }} catch {{
            fatalError("Could not create ModelContainer: \(error)")
        }}
    }}()

    var body: some Scene {{
        WindowGroup {{
            ContentView()
        }}
        .modelContainer(sharedModelContainer)
    }}
}}
"#,
            name = config.name
        )
    } else {
        format!(
            r#"//
//  {name}App.swift
//  {name}
//
//  Created by Ncode.
//

import SwiftUI

@main
struct {name}App: App {{
    var body: some Scene {{
        WindowGroup {{
            ContentView()
        }}
    }}
}}
"#,
            name = config.name
        )
    };
    fs::write(app_source_dir.join(format!("{}App.swift", config.name)), app_swift_content)?;

    // 2b. ContentView.swift
    let content_view_content = if is_swift_data {
        format!(
            r#"//
//  ContentView.swift
//  {name}
//
//  Created by Ncode.
//

import SwiftUI
import SwiftData

struct ContentView: View {{
    @Environment(\.modelContext) private var modelContext
    @Query private var items: [Item]

    var body: some View {{
        NavigationSplitView {{
            List {{
                ForEach(items) {{ item in
                    NavigationLink {{
                        Text("Item at \(item.timestamp, format: Date.FormatStyle(date: .numeric, time: .standard))")
                    }} label: {{
                        Text(item.timestamp, format: Date.FormatStyle(date: .numeric, time: .standard))
                    }}
                }}
                .onDelete(perform: deleteItems)
            }}
            .toolbar {{
                ToolbarItem(placement: .navigationBarTrailing) {{
                    EditButton()
                }}
                ToolbarItem {{
                    Button(action: addItem) {{
                        Label("Add Item", systemImage: "plus")
                    }}
                }}
            }}
        }} detail: {{
            Text("Select an item")
        }}
    }}

    private fn addItem() {{
        withAnimation {{
            let newItem = Item(timestamp: Date())
            modelContext.insert(newItem)
        }}
    }}

    private fn deleteItems(offsets: IndexSet) {{
        withAnimation {{
            for index in offsets {{
                modelContext.delete(items[index])
            }}
        }}
    }}
}}

#Preview {{
    ContentView()
        .modelContainer(for: Item.self, inMemory: true)
}}
"#,
            name = config.name
        )
    } else {
        format!(
            r#"//
//  ContentView.swift
//  {name}
//
//  Created by Ncode.
//

import SwiftUI

struct ContentView: View {{
    var body: some View {{
        VStack {{
            Image(systemName: "globe")
                .imageScale(.large)
                .foregroundStyle(.tint)
            Text("Hello, world!")
        }}
        .padding()
    }}
}}

#Preview {{
    ContentView()
}}
"#,
            name = config.name
        )
    };
    fs::write(app_source_dir.join("ContentView.swift"), content_view_content)?;

    // 2c. Item.swift if SwiftData
    if is_swift_data {
        let item_swift_content = format!(
            r#"//
//  Item.swift
//  {name}
//
//  Created by Ncode.
//

import Foundation
import SwiftData

@Model
final class Item {{
    var timestamp: Date
    
    init(timestamp: Date) {{
        self.timestamp = timestamp
    }}
}}
"#,
            name = config.name
        );
        fs::write(app_source_dir.join("Item.swift"), item_swift_content)?;
    }

    // 2d. Assets.xcassets
    let assets_dir = app_source_dir.join("Assets.xcassets");
    let app_icon_dir = assets_dir.join("AppIcon.appiconset");
    let accent_color_dir = assets_dir.join("AccentColor.colorset");
    fs::create_dir_all(&app_icon_dir)?;
    fs::create_dir_all(&accent_color_dir)?;

    let assets_contents_json = r#"{
  "info" : {
    "author" : "xcode",
    "version" : 1
  }
}
"#;
    fs::write(assets_dir.join("Contents.json"), assets_contents_json)?;
    fs::write(app_icon_dir.join("Contents.json"), assets_contents_json)?;
    fs::write(accent_color_dir.join("Contents.json"), assets_contents_json)?;

    // 3. Tests if requested
    if config.include_tests {
        let tests_dir = project_root.join(format!("{}Tests", config.name));
        let ui_tests_dir = project_root.join(format!("{}UITests", config.name));
        fs::create_dir_all(&tests_dir)?;
        fs::create_dir_all(&ui_tests_dir)?;

        let tests_content = format!(
            r#"//
//  {name}Tests.swift
//  {name}Tests
//
//  Created by Ncode.
//

import Testing
@testable import {name}

struct {name}Tests {{

    @Test func example() async throws {{
        // Write your test here and use APIs like `#expect(...)` to check expected conditions.
    }}

}}
"#,
            name = config.name
        );
        fs::write(tests_dir.join(format!("{}Tests.swift", config.name)), tests_content)?;

        let ui_tests_content = format!(
            r#"//
//  {name}UITests.swift
//  {name}UITests
//
//  Created by Ncode.
//

import XCTest

final class {name}UITests: XCTestCase {{

    override func setUpWithError() throws {{
        continueAfterFailure = false
    }}

    func testExample() throws {{
        let app = XCUIApplication()
        app.launch()
    }}

    func testLaunchPerformance() throws {{
        if #available(macOS 10.15, iOS 13.0, tvOS 13.0, watchOS 7.0, *) {{
            measure(metrics: [XCTApplicationLaunchMetric()]) {{
                XCUIApplication().launch()
            }}
        }}
    }}
}}
"#,
            name = config.name
        );
        fs::write(ui_tests_dir.join(format!("{}UITests.swift", config.name)), ui_tests_content)?;
    }

    Ok(project_root)
}
