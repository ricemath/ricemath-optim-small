import Foundation
import RiceMathOptimSmall

let options = try optionsDefault()
let result = try golden({ x in (x - 2) * (x - 2) }, 0.0, 5.0, options)
print(String(format: "x = %.6f, value = %.6f", result.x, result.value))
