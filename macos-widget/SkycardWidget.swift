import AppKit
import SwiftUI
import WidgetKit

private let kind = "SkycardWeather"

struct City: Decodable {
    let city: String
    let lat: Double
    let lon: Double
    let unit: String
    let skyline: String?

    static var selected: City? {
        guard let data = try? Data(contentsOf: URL.documentsDirectory.appending(path: "city.json")) else { return nil }
        return try? JSONDecoder().decode(City.self, from: data)
    }

    func degrees(_ celsius: Double) -> String {
        let value = unit == "F" ? celsius * 1.8 + 32 : celsius
        return "\(Int(value.rounded()))°"
    }
}

struct Forecast: Codable {
    struct Current: Codable {
        let temperature_2m: Double
        let weather_code: Int
        let is_day: Int
    }

    struct Hourly: Codable {
        let time: [Int]
        let temperature_2m: [Double]
        let weather_code: [Int]
    }

    struct Daily: Codable {
        let temperature_2m_max: [Double]
        let temperature_2m_min: [Double]
    }

    let timezone: String
    let current: Current
    let hourly: Hourly
    let daily: Daily

    static func load(_ city: City) async throws -> Forecast {
        var url = URLComponents(string: "https://api.open-meteo.com/v1/forecast")!
        url.queryItems = [
            .init(name: "latitude", value: String(city.lat)),
            .init(name: "longitude", value: String(city.lon)),
            .init(name: "current", value: "temperature_2m,weather_code,is_day"),
            .init(name: "hourly", value: "temperature_2m,weather_code"),
            .init(name: "daily", value: "temperature_2m_max,temperature_2m_min"),
            .init(name: "timezone", value: "auto"),
            .init(name: "timeformat", value: "unixtime"),
            .init(name: "forecast_days", value: "2")
        ]
        let request = URLRequest(url: url.url!, timeoutInterval: 12)
        let (data, response) = try await URLSession.shared.data(for: request)
        guard (response as? HTTPURLResponse)?.statusCode == 200 else { throw URLError(.badServerResponse) }
        return try JSONDecoder().decode(Forecast.self, from: data)
    }
}

struct WeatherEntry: TimelineEntry {
    let date: Date
    let city: City?
    let forecast: Forecast?

    static let placeholder = WeatherEntry(
        date: .now,
        city: City(city: "Skycard", lat: 0, lon: 0, unit: "C", skyline: nil),
        forecast: Forecast(
            timezone: "GMT", current: .init(temperature_2m: 18, weather_code: 2, is_day: 1),
            hourly: .init(time: [], temperature_2m: [], weather_code: []),
            daily: .init(temperature_2m_max: [20], temperature_2m_min: [12])
        )
    )
}

struct WeatherProvider: TimelineProvider {
    func placeholder(in context: Context) -> WeatherEntry { .placeholder }
    func getSnapshot(in context: Context, completion: @escaping (WeatherEntry) -> Void) {
        if context.isPreview { completion(.placeholder); return }
        Task { completion(await entry()) }
    }
    func getTimeline(in context: Context, completion: @escaping (Timeline<WeatherEntry>) -> Void) {
        Task {
            let weather = await entry()
            let minutes: Double = weather.forecast == nil ? 15 : 30
            completion(Timeline(entries: [weather], policy: .after(.now.addingTimeInterval(minutes * 60))))
        }
    }
    private func entry() async -> WeatherEntry {
        guard let city = City.selected else { return WeatherEntry(date: .now, city: nil, forecast: nil) }
        return WeatherEntry(date: .now, city: city, forecast: try? await Forecast.load(city))
    }
}

private func symbol(_ code: Int, day: Bool = true) -> String {
    switch code {
    case 0, 1: day ? "sun.max.fill" : "moon.stars.fill"
    case 2: day ? "cloud.sun.fill" : "cloud.moon.fill"
    case 3: "cloud.fill"
    case 45, 48: "cloud.fog.fill"
    case 71...77, 85, 86: "cloud.snow.fill"
    case 95...99: "cloud.bolt.rain.fill"
    default: "cloud.rain.fill"
    }
}

struct WeatherView: View {
    @Environment(\.widgetFamily) private var family
    let entry: WeatherEntry
    private var isDay: Bool { entry.forecast?.current.is_day == 1 }

    var body: some View {
        Group {
            if let city = entry.city, let forecast = entry.forecast {
                HStack(spacing: 16) {
                    VStack(alignment: .leading, spacing: 5) {
                        Text(city.city).font(.headline).lineLimit(1)
                        HStack(spacing: 6) {
                            Text(city.degrees(forecast.current.temperature_2m))
                                .font(.system(size: 40, weight: .light))
                                .monospacedDigit()
                                .lineLimit(1)
                                .minimumScaleFactor(0.65)
                            Image(systemName: symbol(forecast.current.weather_code, day: isDay))
                                .symbolRenderingMode(.hierarchical)
                                .font(.system(size: 20))
                        }
                        if let high = forecast.daily.temperature_2m_max.first,
                           let low = forecast.daily.temperature_2m_min.first {
                            Text("H \(city.degrees(high))  L \(city.degrees(low))").font(.caption)
                        }
                    }
                    Spacer(minLength: 0)
                    if family == .systemMedium {
                        Rectangle().fill(.white.opacity(0.25)).frame(width: 1, height: 46)
                        hourly(city, forecast)
                    }
                }
                .padding(.top, 12)
            } else {
                VStack(alignment: .leading, spacing: 8) {
                    Label(entry.city?.city ?? "Skycard", systemImage: "cloud.sun").font(.headline)
                    Text(entry.city == nil ? "Open Skycard and select a city." : "Weather is temporarily unavailable.")
                        .font(.caption)
                }.frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .foregroundStyle(.white)
        // Keep the weather artwork visible in macOS widget stacks and when the
        // system is in a transparent/desktop tinting mode.
        .background(skyGradient)
        .containerBackground(for: .widget) {
            ZStack(alignment: .bottom) {
                skyGradient
                if let skyline = entry.city?.skyline,
                   let data = Data(base64Encoded: skyline),
                   let image = NSImage(data: data) {
                    GeometryReader { geometry in
                        Image(nsImage: image)
                            .resizable()
                            .scaledToFit()
                            .frame(width: geometry.size.width, height: geometry.size.height, alignment: .bottom)
                    }
                    .frame(height: family == .systemMedium ? 52 : 44)
                    .opacity(0.72)
                    .accessibilityHidden(true)
                }
                if entry.forecast != nil {
                    horizon.frame(height: 35)
                        .frame(maxHeight: .infinity, alignment: .top)
                        .accessibilityHidden(true)
                }
            }
            .clipped()
        }
    }

    private var horizon: some View {
        GeometryReader { geometry in
            let width = geometry.size.width
            Path { path in
                path.move(to: CGPoint(x: width * 0.13, y: 32))
                path.addQuadCurve(to: CGPoint(x: width * 0.87, y: 32),
                                  control: CGPoint(x: width / 2, y: 0))
            }
            .stroke(.white.opacity(0.55), style: StrokeStyle(lineWidth: 1, lineCap: .round, dash: [1, 4]))
            Image(systemName: isDay ? "sun.max.fill" : "moon.fill")
                .font(.system(size: 13))
                .foregroundStyle(isDay ? Color.yellow : Color.white)
                .position(x: width / 2, y: 16)
        }
    }

    private var skyGradient: some View {
            let day = entry.forecast?.current.is_day == 1
            return LinearGradient(
                colors: day ? [Color(red: 0.06, green: 0.36, blue: 0.68), Color(red: 0.14, green: 0.45, blue: 0.64)]
                    : [Color(red: 0.07, green: 0.13, blue: 0.21), Color(red: 0.13, green: 0.26, blue: 0.35)],
                startPoint: .topLeading, endPoint: .bottomTrailing
            )
    }

    private func hourly(_ city: City, _ forecast: Forecast) -> some View {
        let hours = forecast.hourly
        let count = min(hours.time.count, min(hours.temperature_2m.count, hours.weather_code.count))
        let indices = (0..<count).filter { hours.time[$0] >= Int(entry.date.timeIntervalSince1970) }.prefix(4)
        let zone = TimeZone(identifier: forecast.timezone) ?? .gmt
        let style = Date.FormatStyle(date: .omitted, time: .shortened, timeZone: zone)
        return HStack(spacing: 9) {
            ForEach(Array(indices), id: \.self) { index in
                VStack(spacing: 6) {
                    Text(Date(timeIntervalSince1970: Double(hours.time[index])), format: style)
                        .lineLimit(1).minimumScaleFactor(0.7)
                    Image(systemName: symbol(hours.weather_code[index], day: forecast.current.is_day == 1))
                    Text(city.degrees(hours.temperature_2m[index]))
                }
                .font(.caption2)
                .monospacedDigit()
                .frame(maxWidth: .infinity)
            }
        }
    }
}

@main
struct SkycardWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: kind, provider: WeatherProvider()) { WeatherView(entry: $0) }
            .configurationDisplayName("Skycard Weather")
            .description("See the current weather and hourly forecast for your selected city.")
            .containerBackgroundRemovable(false)
            .supportedFamilies([.systemSmall, .systemMedium])
    }
}
