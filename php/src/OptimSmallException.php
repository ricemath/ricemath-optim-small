<?php
declare(strict_types=1);

namespace RiceMath\OptimSmall;

/** The one exception class. It has the kind and the fields of the C error detail. */
final class OptimSmallException extends \RuntimeException
{
    /**
     * @param int|null $position index of the argument (from 0), or null
     * @param array<string, mixed> $detail expected, found, index, expectedValue, foundValue, field, reason
     */
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly ?int $position = null,
        public readonly array $detail = [],
        public readonly ?Result $partial = null,
    ) {
        parent::__construct($message, $kind->value);
    }
}
