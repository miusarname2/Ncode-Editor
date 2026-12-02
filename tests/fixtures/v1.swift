//
//  ContentView.swift
//  12dsds
//
//  Created by Ncode.
//

import SwiftUI

struct ContentView: View {
    var body: some View {
        ZStack {
            Color.blue.opacity(0.08)

            VStack(spacing: 20) {
                // Encabezado
                HStack(spacing: 12) {
                    Image(systemName: "person.crop.circle.fill")
                        .imageScale(.large)
                        .foregroundStyle(.tint)

                    VStack(alignment: .leading, spacing: 2) {
                        Text("Oscar Álvarez")
                            .font(.headline)
                        Text("Full Stack Developer")
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                    }

                    Spacer()

                    Image(systemName: "bell.fill")
                        .imageScale(.medium)
                        .foregroundStyle(.orange)
                }
                .padding()
                .background(Color.white)
                .cornerRadius(14)

                // Tarjetas de métricas
                HStack(spacing: 12) {
                    VStack {
                        Image(systemName: "star.fill")
                            .imageScale(.small)
                            .foregroundStyle(.yellow)
                        Text("128")
                            .font(.title2)
                            .fontWeight(.bold)
                        Text("Stars")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                    .frame(maxWidth: .infinity)
                    .padding()
                    .background(Color.white)
                    .cornerRadius(12)

                    VStack {
                        Image(systemName: "flame.fill")
                            .imageScale(.small)
                            .foregroundStyle(.red)
                        Text("42")
                            .font(.title2)
                            .fontWeight(.bold)
                        Text("Racha")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                    .frame(maxWidth: .infinity)
                    .padding()
                    .background(Color.white)
                    .cornerRadius(12)
                }

                // Lista de filas
                VStack(spacing: 0) {
                    HStack {
                        Image(systemName: "folder.fill")
                            .foregroundStyle(.tint)
                        Text("Proyectos")
                        Spacer()
                        Image(systemName: "chevron.right")
                            .foregroundStyle(.secondary)
                    }
                    .padding()

                    Divider()

                    HStack {
                        Image(systemName: "gearshape.fill")
                            .foregroundStyle(.gray)
                        Text("Ajustes")
                        Spacer()
                        Image(systemName: "chevron.right")
                            .foregroundStyle(.secondary)
                    }
                    .padding()
                }
                .background(Color.white)
                .cornerRadius(12)

                Spacer()

                // Botones
                VStack(spacing: 10) {
                    Button("Continuar") { }
                        .padding()
                        .frame(maxWidth: .infinity)
                        .background(Color.blue)
                        .foregroundStyle(.white)
                        .cornerRadius(12)

                    Button("Cancelar") { }
                        .foregroundStyle(.tint)
                }
            }
            .padding()
        }
    }
}

#Preview {
    ContentView()
}