int __usercall sub_4C6E30@<eax>(_DWORD *a1@<eax>)
{
  _DWORD *v2; // edx
  int i; // [esp+4h] [ebp-8h]
  int v5; // [esp+8h] [ebp-4h]

  if ( *a1 != 6308 )
    return 0;
  for ( i = 0; i < a1[1104]; ++i )
  {
    if ( (int)a1[28 * i + 1116] >= 0 )
    {
      v5 = sub_473450(&a1[28 * i + 1116]);
      v2 = &a1[28 * i];
      if ( v5 >= 0 )
      {
        v2[1117] = v5;
      }
      else if ( ((int)v2[1117] < 50 || (int)a1[28 * i + 1117] > 499)
             && ((int)a1[28 * i + 1117] < 500 || (int)a1[28 * i + 1117] > 599) )
      {
        return 0;
      }
    }
  }
  return 1;
}
