type RecordProps<K extends Record<string, any>> = {
  recordValue: K;
  convert?: Record<keyof K, string>;
};

export default function RecordRender<K extends Record<string, any>>({
  recordValue,
  convert,
}: RecordProps<K>) {
  return (
    <div>
      {Object.keys(recordValue).map((key) => (
        <div>
          {convert?.[key] ?? key}
          {recordValue[key]}
        </div>
      ))}
    </div>
  );
}
