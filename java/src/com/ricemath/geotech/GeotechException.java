package com.ricemath.geotech;

/** An error of a call: the kind, the name of the invalid argument and the reason. */
public final class GeotechException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** The name of the kind. */
    private final String kind;
    /** The name of the invalid argument. */
    private final String argument;
    /** The reason. */
    private final String reason;
    /** The line of a settings text. */
    private final int line;
    /** The index of a bad batch element. */
    private final long badIndex;

    /**
     * Make an error.
     *
     * @param kind the name of the kind, for example {@code OutOfRange}
     * @param argument the name of the invalid argument (may be empty)
     * @param reason the reason (may be empty)
     * @param line the line of a settings text, or 0
     * @param badIndex the index of the first invalid element of a batch call, or -1
     */
    public GeotechException(String kind, String argument, String reason, int line, long badIndex) {
        super(kind + (argument.isEmpty() ? "" : " (" + argument + ")") + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
        this.line = line;
        this.badIndex = badIndex;
    }

    /**
     * The kind, for example {@code OutOfRange} or {@code CfgUnknownKey}.
     *
     * @return the kind
     */
    public String kind() {
        return kind;
    }

    /**
     * The name of the invalid argument.
     *
     * @return the name, maybe empty
     */
    public String argument() {
        return argument;
    }

    /**
     * The reason.
     *
     * @return the reason, maybe empty
     */
    public String reason() {
        return reason;
    }

    /**
     * The line of a settings text.
     *
     * @return the line, or 0
     */
    public int line() {
        return line;
    }

    /**
     * The index of the first invalid element of a batch call.
     *
     * @return the index, or -1
     */
    public long badIndex() {
        return badIndex;
    }
}
