struct ReadBuffer<T> {
    Ptr<T, Access.Read> value;
};

struct ReadWriteBuffer<T> {
    Ptr<T> value;
};
