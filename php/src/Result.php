<?php
declare(strict_types=1);

namespace RiceMath\OptimSmall;

/** The outputs of one call: arrays, numbers, and structs as arrays, by the C name. */
final readonly class Result
{
    /** @param array<string, mixed> $values */
    public function __construct(public array $values)
    {
    }

    /** Return one output by name. */
    public function get(string $name): mixed
    {
        if (!array_key_exists($name, $this->values)) {
            throw new \OutOfBoundsException('no output named ' . $name);
        }
        return $this->values[$name];
    }
}
