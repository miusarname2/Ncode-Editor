import SwiftUI

struct ContentView: View {
    var body: some View {
        VStack(spacing: 16) {
            HStack(spacing: 12) {
                ForEach(0..<3) { i in
                    ZStack {
                        Circle()
                            .fill(Color.blue.opacity(0.12))
                            .frame(width: 44, height: 44)
                        Image(systemName: "star.fill")
                            .foregroundStyle(.tint)
                    }
                }
            }

            HStack(spacing: 10) {
                Capsule()
                    .fill(Color.green.opacity(0.2))
                    .frame(width: 90, height: 28)

                RoundedRectangle(cornerRadius: 10)
                    .fill(Color.blue.opacity(0.12))
                    .frame(width: 120, height: 60)
            }
        }
        .padding()
    }
}

#Preview {
    ContentView()
}
