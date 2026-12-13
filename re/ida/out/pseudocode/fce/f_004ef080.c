_DWORD *__usercall sub_4EF080@<eax>(_DWORD *result@<eax>)
{
  if ( result[3] != 0 )
  {
    qmemcpy((char *)result + result[11] + 8248, (char *)result + result[5] + 8248, 12 * result[3]);
    qmemcpy((char *)result + result[12] + 8248, (char *)result + result[6] + 8248, 12 * result[3]);
    return (_DWORD *)sub_547C8C(0, 4 * result[3]);
  }
  return result;
}
