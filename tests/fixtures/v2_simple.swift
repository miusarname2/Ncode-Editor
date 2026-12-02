import SwiftUI

struct Task: Identifiable {
    let id = UUID()
    let title: String
    let done: Bool
}

struct ContentView: View {
    let tasks = [
        Task(title: "Revisar PR", done: true),
        Task(title: "Desplegar", done: false),
        Task(title: "Escribir tests", done: false)
    ]

    var body: some View {
        NavigationStack {
            Form {
                Section("Perfil") {
                    Text("Nombre")
                    Toggle("Notificaciones", isOn: .constant(true))
                }

                Section("Tareas") {
                    ForEach(tasks) { task in
                        HStack {
                            Image(systemName: "circle")
                                .foregroundStyle(.secondary)
                            Text(task.title)
                        }
                    }
                }

                Section {
                    LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())]) {
                        ForEach(0..<4) { i in
                            RoundedRectangle(cornerRadius: 10)
                                .fill(Color.blue.opacity(0.2))
                                .frame(height: 60)
                                .overlay(Text("\(i + 1)"))
                        }
                    }
                }
            }
            .navigationTitle("Panel")
        }
    }
}

#Preview {
    ContentView()
}