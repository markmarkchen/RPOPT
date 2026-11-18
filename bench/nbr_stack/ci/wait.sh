cd ~/rpopt/nbr-stack/ci
while squeue -u $USER -h -n nbrci-tests-build | grep -q .; do sleep 15; done
cat logs/nbrci-tests-build_46159711.out | tail -3
N=$(wc -l < tests/manifest.txt)
J=$(sbatch --parsable --array=0-$((N-1)) scripts/ci_task.sbatch)
echo "array $J N=$N"
sleep 30
while true; do
  n=$(squeue -u $USER -h -n nbrci_test -t PD | wc -l)
  r=$(squeue -j $J -h -t R -o "%M" | awk -F: 'NF==2 && $1<12 {c++} NF==3 {} END{print c+0}')
  tot=$(squeue -j $J -h | wc -l)
  [ "$tot" -eq 0 ] && break
  [ "$n" -eq 0 ] && [ "$r" -eq 0 ] && break
  sleep 20
done
squeue -j $J -h -o "%i %M"
ls tests/out/*.txt | wc -l
cat tests/out/*.txt | awk '{for(i=1;i<=NF;i++){if($i=="passed;")p+=$(i-1); if($i=="failed;")f+=$(i-1); if($i=="ignored;")g+=$(i-1)}} END{print "passed",p,"failed",f,"ignored",g}'
grep -v "rc=0" tests/out/*.txt | head
grep -h clip_fast tests/out/*.txt
cat tests/census_check.txt | tail -2
