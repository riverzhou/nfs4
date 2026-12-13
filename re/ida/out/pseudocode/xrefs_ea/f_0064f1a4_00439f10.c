int __usercall sub_439F10@<eax>(float *a1@<eax>, int a2@<edx>)
{
  int v3; // [esp+18h] [ebp-8h]

  v3 = a2 + 1;
  if ( a2 + 1 >= dword_65A9D0 )
    v3 = 0;
  if ( (*(float *)(dword_64F1A4 + 84 * a2 + 8) - *(float *)(dword_64F1A4 + 84 * v3 + 8))
     * (*a1 - *(float *)(dword_64F1A4 + 84 * v3)) < (a1[2] - *(float *)(dword_64F1A4 + 84 * v3 + 8))
                                                  * (*(float *)(dword_64F1A4 + 84 * a2)
                                                   - *(float *)(dword_64F1A4 + 84 * v3)) )
    return 8;
  else
    return 2;
}
