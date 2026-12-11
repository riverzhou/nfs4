int __usercall sub_41C360@<eax>(int a1@<eax>, double a2@<st0>)
{
  int v2; // edx
  int result; // eax
  int v4; // [esp+4h] [ebp-Ch]
  int i; // [esp+8h] [ebp-8h]
  int v6; // [esp+Ch] [ebp-4h]

  v4 = sub_548540(a1);
  v2 = (dword_65A9D0 + 1) / 2;
  v6 = 5 * dword_65A9D0 + v2;
  if ( v4 != 0 )
  {
    dword_5CD090 = v4;
    dword_5CD094 = v2 + v4;
    dword_5CD098 = dword_65A9D0 + v2 + v4;
    if ( sub_545940() < v6 )
    {
      dword_5CD090 = sub_545990();
      dword_5CD094 = (dword_65A9D0 + 1) / 2 + dword_5CD090;
      dword_5CD098 = dword_65A9D0 + dword_5CD094;
      sub_548660(dword_5CD090, dword_5CD090);
      sub_545B30();
      for ( i = 0; i < dword_65A9D0; ++i )
      {
        sub_41C550(i, 0);
        sub_41E0D0(2.0);
        *(float *)(dword_5CD098 + 4 * i) = a2;
      }
    }
  }
  result = sub_545940();
  if ( result != v6 )
    return sub_4010E0(aInvalidSpeedFi);
  return result;
}
