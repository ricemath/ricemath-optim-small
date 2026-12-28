<?php
declare(strict_types=1);

namespace RiceMath\OptimSmall;

/** Loads the C library and moves data between PHP and C. */
final class Native
{
    private const LIB = 'ricemath_optim_small_capi';
    private static ?\FFI $ffi = null;
    /** @var list<string> */
    private static array $tried = [];

    /** Forget the loaded library, so that the next call loads it again. */
    public static function reset(): void
    {
        self::$ffi = null;
        self::$tried = [];
    }

    /** @return list<string> the places that the loader tried */
    public static function tried(): array
    {
        return self::$tried;
    }

    /** Return the FFI object. Order: RICEMATH_OPTIM_SMALL_LIB, php/lib/, the system search. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        $decl = (string) file_get_contents(__DIR__ . '/declarations.h');
        $names = ['lib' . self::LIB . '.so', 'lib' . self::LIB . '.dylib', self::LIB . '.dll'];
        $places = [];
        $env = getenv('RICEMATH_OPTIM_SMALL_LIB');
        if ($env !== false && $env !== '') {
            $places[] = $env;
        }
        foreach ($names as $name) {
            $local = dirname(__DIR__) . '/lib/' . $name;
            if (is_file($local)) {
                $places[] = $local;
            }
        }
        $places = array_merge($places, $names);
        self::$tried = [];
        foreach ($places as $place) {
            self::$tried[] = $place;
            try {
                return self::$ffi = \FFI::cdef($decl, $place);
            } catch (\Throwable) {
                continue;
            }
        }
        $text = 'cannot load the C library; tried: ' . implode(', ', self::$tried)
            . '. Set RICEMATH_OPTIM_SMALL_LIB to the full path of the library file.';
        throw new OptimSmallException(ErrorKind::Library, $text);
    }

    /**
     * Call one C function by name.
     *
     * @param list<mixed> $args the visible arguments, in order
     */
    public static function call(string $name, array $args): mixed
    {
        $ffi = self::ffi();
        $spec = Spec::FUNCTIONS[$name];
        $cargs = [];
        $outs = [];
        $vals = [];
        $keep = [];
        $caught = [];
        $detail = null;
        $next = 0;
        foreach ($spec['params'] as [$kind, $pname, $ctype, $const]) {
            switch ($kind) {
                case 'cb':
                    $cargs[] = self::callback($ctype, $args[$next++], $caught);
                    break;
                case 'ctx':
                    $cargs[] = null;
                    break;
                case 'detail':
                    $detail = $ffi->new('rm_optimsmall_error_detail');
                    $cargs[] = \FFI::addr($detail);
                    break;
                case 'opts':
                    $cargs[] = \FFI::addr(self::options($ffi, $ctype, $args[$next++]));
                    break;
                case 'arr_in':
                case 'arr_io':
                    $values = $args[$next++];
                    $buf = self::buffer($ffi, $ctype, $values);
                    $vals[$pname . '_len'] = count($values);
                    $cargs[] = $buf;
                    $keep[$pname] = $buf;
                    if ($kind === 'arr_io') {
                        $outs[$pname] = [$kind, $buf, $ctype];
                    }
                    break;
                case 'len':
                    $cargs[] = $vals[$pname] ?? 0;
                    break;
                case 'work':
                    $count = self::workLen($ffi, $name, $vals);
                    $buf = $ffi->new(self::scalarType($ctype) . '[' . max($count, 1) . ']');
                    $vals['work_len'] = $count;
                    $cargs[] = $buf;
                    break;
                case 'struct_out':
                    $struct = $ffi->new($ctype);
                    $cargs[] = \FFI::addr($struct);
                    $outs[$pname] = [$kind, $struct, $ctype];
                    break;
                case 'scalar_out':
                    $cell = $ffi->new($ctype . '[1]');
                    $cargs[] = $cell;
                    $outs[$pname] = [$kind, $cell, $ctype];
                    break;
                default:
                    $value = $args[$next++];
                    $vals[$pname] = $value;
                    $cargs[] = $value;
            }
        }
        $status = $ffi->$name(...$cargs);
        foreach ($caught as $error) {
            throw $error;
        }
        if ($detail === null) {
            return $spec['ret'] === 'const char *' || $spec['ret'] === 'constchar*'
                ? \FFI::string($status) : (int) $status;
        }
        $result = new Result(self::collect($outs));
        if ($status !== 0) {
            throw self::error((int) $status, $detail, $result);
        }
        return $result;
    }

    /** Return the C scalar type of a pointer parameter type. */
    private static function scalarType(string $ctype): string
    {
        return $ctype;
    }

    /** @param array<string, array{string, mixed, string}> $outs */
    private static function collect(array $outs): array
    {
        $values = [];
        foreach ($outs as $name => [$kind, $cdata, $ctype]) {
            if ($kind === 'arr_io') {
                $values[$name] = self::toArray($cdata, count($cdata));
            } elseif ($kind === 'scalar_out') {
                $values[$name] = $cdata[0];
            } else {
                $row = [];
                foreach (Spec::STRUCTS[$ctype] as $field) {
                    $row[$field] = $cdata->$field;
                }
                $values[$name] = $row;
            }
        }
        return $values;
    }

    /** Make the exception of a failed call. */
    private static function error(int $status, \FFI\CData $detail, Result $partial): OptimSmallException
    {
        $kind = ErrorKind::tryFrom($status & 255) ?? ErrorKind::UnknownError;
        $position = ($status >> 8) > 0 ? ($status >> 8) - 1 : null;
        $set = $detail->set;
        $info = [
            'expected' => ($set & 1) ? $detail->expected : null,
            'found' => ($set & 2) ? $detail->found : null,
            'index' => ($set & 4) ? $detail->index : null,
            'expectedValue' => ($set & 8) ? $detail->expected_value : null,
            'foundValue' => ($set & 16) ? $detail->found_value : null,
            'field' => explode("\0", \FFI::string($detail->field, 32), 2)[0],
            'reason' => explode("\0", \FFI::string($detail->reason, 128), 2)[0],
        ];
        $text = $kind->name . ': ' . $info['reason']
            . ($info['field'] !== '' ? ' (field ' . $info['field'] . ')' : '')
            . ($position !== null ? ' (argument ' . $position . ')' : '');
        return new OptimSmallException($kind, $text, $position, $info, $partial);
    }

    /** Make a C array from a PHP array. */
    private static function buffer(\FFI $ffi, string $ctype, array $values): \FFI\CData
    {
        $buf = $ffi->new($ctype . '[' . max(count($values), 1) . ']');
        $isFloat = $ctype === 'double' || $ctype === 'float';
        $i = 0;
        foreach ($values as $value) {
            $buf[$i++] = $isFloat ? (float) $value : (int) $value;
        }
        return $buf;
    }

    /** Read a C array into a PHP list. */
    private static function toArray(mixed $cdata, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; ++$i) {
            $out[] = $cdata[$i];
        }
        return $out;
    }

    /** Make an options struct from the defaults and the given overrides. */
    private static function options(\FFI $ffi, string $ctype, ?array $given): \FFI\CData
    {
        $options = $ffi->new($ctype);
        $fn = $ctype === 'rm_optimsmall_options_f32'
            ? 'rm_optimsmall_options_default_f32' : 'rm_optimsmall_options_default';
        $ffi->$fn(\FFI::addr($options), null);
        foreach ($given ?? [] as $field => $value) {
            if (!is_string($field) || !property_exists($options, $field) && !self::hasField($options, $field)) {
                throw new OptimSmallException(ErrorKind::InvalidInput, 'unknown option: ' . $field);
            }
            $options->$field = $value;
        }
        return $options;
    }

    /** Tell whether a struct has a field. */
    private static function hasField(\FFI\CData $struct, string $field): bool
    {
        try {
            $struct->$field;
            return true;
        } catch (\Throwable) {
            return false;
        }
    }

    /** Return the length of the work buffer of a function, from its C length function. */
    private static function workLen(\FFI $ffi, string $name, array $v): int
    {
        $base = preg_replace('/_f32$/', '', substr($name, strlen('rm_optimsmall_')));
        $n = (int) ($v['x_len'] ?? $v['n'] ?? 0);
        $m = (int) ($v['m'] ?? 0);
        $len = static fn (string $fn, int ...$a): int => (int) $ffi->{'rm_optimsmall_' . $fn}(...$a);
        return match (true) {
            str_starts_with($base, 'nelder_mead') => $len('nelder_mead_work_len', $n),
            str_starts_with($base, 'powell') => $len('powell_work_len', $n),
            $base === 'bfgs', $base === 'bfgs_fd' => $len($base . '_work_len', $n),
            $base === 'lbfgs' => $len('lbfgs_work_len', $n, (int) $v['history']),
            $base === 'levenberg_marquardt_robust' => $len('lm_robust_work_len', $m, $n),
            str_starts_with($base, 'levenberg_marquardt') => $len('lm_work_len', $m, $n),
            str_starts_with($base, 'odr_fit_model'), str_starts_with($base, 'odr_') => $len(
                'odr_work_len',
                (int) $v['n'],
                (int) ($v['beta_len'] ?? 0),
                $m,
                (int) ($v['q'] ?? 1),
            ),
            str_starts_with($base, 'curve_') => $len('curve_work_len', (int) $v['curve'], (int) ($v['x_len'] ?? 0)),
            str_starts_with($base, 'nnls'), $base === 'bounded_least_squares' => $len('nnls_work_len', $m, $n),
            default => ($n + 1) * ($m + $n + 2) + $m + (int) ($v['r0_len'] ?? 0) + 16,
        };
    }

    /** Read a C pointer as a PHP list. */
    private static function arr(mixed $ptr, int $count): array
    {
        return self::toArray($ptr, $count);
    }

    /** Write a PHP list into a C pointer, up to the room that the C side gave. */
    private static function put(mixed $ptr, mixed $values, int $room): void
    {
        $i = 0;
        foreach ($values as $value) {
            if ($i >= $room) {
                break;
            }
            $ptr[$i++] = (float) $value;
        }
    }

    /**
     * Make the C callback of a PHP callable. An exception inside the callback is kept and
     * thrown after the C call returns.
     *
     * @param list<\Throwable> $caught
     */
    private static function callback(string $ctype, callable $user, array &$caught): \Closure
    {
        $kind = preg_replace('/^rm_optimsmall_|_f32$/', '', $ctype);
        $guard = static function (callable $body, mixed $fallback) use (&$caught): \Closure {
            return static function (...$a) use ($body, $fallback, &$caught) {
                try {
                    return $body(...$a);
                } catch (\Throwable $e) {
                    $caught[] = $e;
                    return $fallback;
                }
            };
        };
        return match ($kind) {
            'fn1' => $guard(static fn ($x, $c) => (float) $user((float) $x), NAN),
            'fn_n' => $guard(static fn ($x, $n, $c) => (float) $user(self::arr($x, (int) $n)), NAN),
            'fn_vec' => $guard(static function ($x, $n, $out, $len, $c) use ($user): void {
                self::put($out, $user(self::arr($x, (int) $n)), (int) $len);
            }, null),
            default => self::callbackMore($kind, $user, $guard),
        };
    }

    /** Make the callbacks that return more than one number. */
    private static function callbackMore(string $kind, callable $user, \Closure $guard): \Closure
    {
        return match ($kind) {
            'fn_grad' => $guard(static function ($x, $n, $g, $c) use ($user): float {
                [$value, $grad] = $user(self::arr($x, (int) $n));
                self::put($g, $grad, (int) $n);
                return (float) $value;
            }, NAN),
            'fn_odr' => $guard(static function ($x, $m, $beta, $p, $out, $q, $c) use ($user): void {
                self::put($out, $user(self::arr($x, (int) $m), self::arr($beta, (int) $p)), (int) $q);
            }, null),
            'fn_odr_deriv' => $guard(static function ($x, $m, $beta, $p, $g, $gl, $xd, $xl, $c) use ($user): void {
                [$gv, $xv] = $user(self::arr($x, (int) $m), self::arr($beta, (int) $p));
                self::put($g, $gv, (int) $gl);
                self::put($xd, $xv, (int) $xl);
            }, null),
            default => throw new OptimSmallException(ErrorKind::InvalidInput, 'unknown callback type ' . $kind),
        };
    }
}
